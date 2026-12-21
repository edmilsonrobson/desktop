//! Updates on Windows (see `update.rs` for the checks every system shares).
//!
//! The release build reads the Windows release's feed: the newest version, its installer
//! (`Nimbra-Setup-<version>.exe` on Nimbra's GitHub releases), the installer's SHA-256, and
//! Nimbra's Ed25519 signature of that version and checksum. The installer is not signed by
//! Microsoft yet, so the signature is what says it is Nimbra's: the key that makes it is
//! kept only as a GitHub secret, and the one that checks it is built in (`KEY`). An
//! installer that fails either check is never kept, and never run.
//!
//! A checked installer waits in `%LOCALAPPDATA%\Nimbra\Cache\update`, with the version it
//! is. Once Nimbra quits it runs there quietly (`/VERYSILENT`), replacing nimbra.exe, and
//! opens the new Nimbra when the person asked for a restart (`/RELAUNCH=1`, see
//! `windows/installer.iss`). Nimbra downloads it itself, so it carries no mark of the web
//! and Windows does not stop it as a file from a browser.

use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, anyhow, bail};

use super::{Manifest, Reporter, download, newer, work_dir};

/// Nimbra's update key (in `update.rs`, shared with the Linux tarball).
use super::UPDATE_KEY as KEY;

/// The checked installer, and the file with its version, in the update folder.
const INSTALLER: &str = "Nimbra-Setup.exe";
const VERSION: &str = "version";

/// The installer's own uninstaller, next to nimbra.exe only in a copy it installed.
const UNINSTALLER: &str = "unins000.exe";

/// What the release signs: the version and the installer's checksum, so a genuine
/// installer can't be passed off as another version (an older one as the newest).
fn signed_text(version: &str, sha256: &str) -> String {
    format!(
        "nimbra-windows-update\nversion={version}\nsha256={}\n",
        sha256.to_ascii_lowercase()
    )
}

/// Whether `signature` (base64) is Nimbra's for this version and checksum.
fn signed_by_nimbra(key: &[u8; 32], version: &str, sha256: &str, signature: &str) -> bool {
    super::signed_with(key, &signed_text(version, sha256), signature)
}

/// The installed nimbra.exe this process runs from: only a copy the installer put there
/// updates itself (not one run from a build folder or a download).
pub fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    exe.parent()?.join(UNINSTALLER).is_file().then_some(exe)
}

/// The version waiting in the update folder, if one is and it is newer than this one. One
/// that is not (it has been installed) is cleared away.
pub fn staged() -> Option<String> {
    let work = work_dir()?;
    let version = std::fs::read_to_string(work.join(VERSION)).ok()?;
    let version = version.trim();
    if newer(version, env!("CARGO_PKG_VERSION")) && work.join(INSTALLER).is_file() {
        return Some(version.to_string());
    }
    let _ = std::fs::remove_dir_all(&work);
    None
}

/// Downloads the installer into `work` and keeps it only if it is the one Nimbra released
/// for this version.
pub(super) fn fetch_and_unpack(
    agent: &ureq::Agent,
    manifest: &Manifest,
    work: &Path,
    reporter: &Reporter,
) -> Result<()> {
    if manifest.signature.is_empty() {
        bail!("{}", t!("system-update-error-not-signed"));
    }
    let bytes = download(agent, manifest, reporter)?;
    if !signed_by_nimbra(
        &KEY,
        &manifest.version,
        &manifest.sha256,
        &manifest.signature,
    ) {
        bail!("{}", t!("system-update-error-not-signed"));
    }
    std::fs::write(work.join(INSTALLER), &bytes)
        .with_context(|| t!("system-update-error-saving"))?;
    // Last, so a half-saved update is never taken for a ready one.
    std::fs::write(work.join(VERSION), &manifest.version)
        .with_context(|| t!("system-update-error-saving"))?;
    Ok(())
}

/// Runs the waiting installer, which replaces nimbra.exe once this process has quit (it
/// closes what is left of it), and opens the new Nimbra again if `relaunch`. Does nothing
/// when no update is waiting.
pub fn install_on_quit(relaunch: bool) {
    if staged().is_none() {
        return;
    }
    let Some(installer) = work_dir().map(|work| work.join(INSTALLER)) else {
        return;
    };
    let _ = run_installer(&installer, relaunch);
}

fn run_installer(installer: &Path, relaunch: bool) -> Result<()> {
    // Its own process, not tied to this one or its console: it outlives Nimbra.
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let mut command = Command::new(installer);
    command
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/CLOSEAPPLICATIONS",
        ])
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if relaunch {
        command.arg("/RELAUNCH=1");
    }
    command
        .spawn()
        .map(drop)
        .map_err(|e| anyhow!("starting the installer: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _};
    use base64::Engine as _;

    const SHA: &str = "d0d8030a50fa031a48be09b83a7d431be96e9d6581c54e85a04cc4da604fc81a";

    fn sign(key: &Ed25519KeyPair, version: &str, sha: &str) -> String {
        let signature = key.sign(signed_text(version, sha).as_bytes());
        base64::engine::general_purpose::STANDARD.encode(signature)
    }

    #[test]
    fn only_nimbras_signature_for_this_version_and_file_is_taken() {
        let ours = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
        let public = <[u8; 32]>::try_from(ours.public_key().as_ref()).unwrap();
        let good = sign(&ours, "0.1.27", SHA);
        assert!(signed_by_nimbra(&public, "0.1.27", SHA, &good));
        // The same signature for another version, or another file.
        assert!(!signed_by_nimbra(&public, "0.1.28", SHA, &good));
        let other_file = SHA.replace('d', "e");
        assert!(!signed_by_nimbra(&public, "0.1.27", &other_file, &good));
        // Someone else's key.
        let theirs = Ed25519KeyPair::from_seed_unchecked(&[9; 32]).unwrap();
        assert!(!signed_by_nimbra(
            &public,
            "0.1.27",
            SHA,
            &sign(&theirs, "0.1.27", SHA)
        ));
        // Not a signature at all.
        assert!(!signed_by_nimbra(&public, "0.1.27", SHA, ""));
        assert!(!signed_by_nimbra(&public, "0.1.27", SHA, "not base64!"));
    }

    #[test]
    fn the_checksum_is_signed_in_lowercase() {
        assert_eq!(
            signed_text("0.1.27", &SHA.to_ascii_uppercase()),
            signed_text("0.1.27", SHA)
        );
    }

    #[test]
    fn a_release_signature_checks_with_the_built_in_key() {
        // Made as the release workflow makes them (`openssl pkeyutl -sign -rawin`), with
        // the real key, for version 0.0.0 of a file with checksum SHA.
        let release = "NKHfY8PSAb+PaNjlTMFzkL6foO6e5QmFXdDqN91ZfZ6uRCt53yTs6SAMASQqepzFQhtTpnGqTid0ZwM3nC4fCQ==";
        assert!(signed_by_nimbra(&KEY, "0.0.0", SHA, release));
        assert!(!signed_by_nimbra(&KEY, "0.0.1", SHA, release));
    }
}
