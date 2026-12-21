//! Pasted images and files in the composer: reading clipboard files or images, converting
//! non-web image formats (such as macOS TIFF) to PNG, and mapping inline images between
//! lightweight editor placeholders (`nimbra-img:<id>`) and `data:` URLs so typing never
//! ships megabytes of base64 over the editor's IPC channel.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nimbra_core::mail;
use nimbra_core::rich::{ImageKind, sniff};

/// Prefix of the lightweight image placeholder kept inside the editor's IPC messages.
pub const REF_PREFIX: &str = "nimbra-img:";

/// One inline image held by an open composer, ready to display or send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineImage {
    pub id: String,
    pub mime: &'static str,
    /// Decoded byte length (what is sent in the MIME part).
    pub bytes: usize,
    /// `data:image/<kind>;base64,...` ready for `<img>` and `nimbra-core::mail::Outgoing`.
    pub data_uri: String,
    /// The file it was read from (pasted or dropped files): its alt text to begin with.
    pub name: Option<String>,
}

/// Media read from the system clipboard on paste.
#[derive(Debug)]
pub enum ClipboardMedia {
    /// Files copied in Finder, Explorer or a file manager.
    Files(Vec<PathBuf>),
    /// Raw image bytes copied directly (screenshot, browser "Copy Image", image editor).
    Image(Vec<u8>),
}

/// Why a paste failed, shown to the user in their language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteError {
    /// Over Gmail's 25 MB, counting what is already attached and inline.
    TooLarge,
    /// A picture that could not be read or converted (corrupt, unsupported, too big to decode).
    Picture,
    /// A copied file that could not be opened or read.
    File,
}

impl PasteError {
    /// The message for the composer's error line.
    pub fn message(self) -> gpui::SharedString {
        match self {
            PasteError::TooLarge => t!("compose-too-large"),
            PasteError::Picture => t!("compose-paste-picture-failed"),
            PasteError::File => t!("compose-paste-file-failed"),
        }
    }
}

/// What a paste of copied files becomes: pictures to insert, other paths to attach.
#[derive(Debug, Default)]
pub struct PastedFiles {
    pub images: Vec<InlineImage>,
    /// Handed to `attach_files`, which reads them and reports folders.
    pub attach: Vec<PathBuf>,
}

/// At most this many copied files are taken from one paste, as `attach_files` does.
const MAX_FILES: usize = 20;

/// Whether `path` has an image file extension that can be inserted inline (one the `image`
/// crate's enabled formats can read).
pub fn is_image_path(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "tif" | "tiff"
    )
}

/// Splits copied paths into image files (to insert inline) and everything else (to attach
/// as files, or report folders via `attach_files`). Touches the disk: run it off the UI
/// thread.
pub fn split_pasted_paths(paths: Vec<PathBuf>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut images = Vec::new();
    let mut files = Vec::new();
    for path in paths.into_iter().take(MAX_FILES) {
        if is_image_path(&path) && path.is_file() {
            images.push(path);
        } else {
            files.push(path);
        }
    }
    (images, files)
}

/// Reads copied files for a paste, with `used` bytes already attached or inline: image
/// files become inline pictures, the rest is left for `attach_files`. The files to attach
/// count toward the limit first, so pictures and attachments together stay within it.
/// Blocking file reads and decoding: run it on the background executor.
pub fn prepare_pasted_files(paths: Vec<PathBuf>, used: u64) -> Result<PastedFiles, PasteError> {
    let (image_paths, attach) = split_pasted_paths(paths);
    let mut total = used;
    for path in &attach {
        if let Ok(meta) = std::fs::metadata(path)
            && meta.is_file()
        {
            total = total.saturating_add(meta.len());
        }
    }
    let mut images = Vec::with_capacity(image_paths.len());
    for path in image_paths {
        let remaining = mail::ATTACHMENT_LIMIT.saturating_sub(total);
        let bytes = read_capped(&path, remaining)?;
        let mut img = prepare_image(&bytes)?;
        img.name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        total = total.saturating_add(img.bytes as u64);
        if total > mail::ATTACHMENT_LIMIT {
            return Err(PasteError::TooLarge);
        }
        images.push(img);
    }
    Ok(PastedFiles { images, attach })
}

/// Prepares image bytes copied straight to the clipboard, with `used` bytes already
/// attached or inline. Decoding may be slow: run it on the background executor.
pub fn prepare_pasted_image(bytes: &[u8], used: u64) -> Result<InlineImage, PasteError> {
    let img = prepare_image(bytes)?;
    if used.saturating_add(img.bytes as u64) > mail::ATTACHMENT_LIMIT {
        return Err(PasteError::TooLarge);
    }
    Ok(img)
}

/// Reads `path` whole, refusing it before reading when it is over `limit` bytes. The read
/// itself stops past `limit` too, in case the file grows in between.
fn read_capped(path: &Path, limit: u64) -> Result<Vec<u8>, PasteError> {
    use std::io::Read as _;
    let file = std::fs::File::open(path).map_err(|_| PasteError::File)?;
    let len = file.metadata().map_err(|_| PasteError::File)?.len();
    if len > limit {
        return Err(PasteError::TooLarge);
    }
    let mut bytes = Vec::with_capacity(len as usize);
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| PasteError::File)?;
    if bytes.len() as u64 > limit {
        return Err(PasteError::TooLarge);
    }
    Ok(bytes)
}

/// Bounds for decoding a pasted picture that has to be converted (TIFF), so a crafted file
/// cannot make the decoder allocate without end.
fn decode_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    limits
}

/// Prepares raw image bytes for inline display and sending: PNG, JPEG, GIF and WebP are
/// kept as-is; other decodable formats (such as macOS TIFF) are converted to PNG.
pub fn prepare_image(bytes: &[u8]) -> Result<InlineImage, PasteError> {
    if bytes.is_empty() {
        return Err(PasteError::Picture);
    }
    let (mime, encoded): (&'static str, std::borrow::Cow<'_, [u8]>) = match sniff(bytes) {
        Some(ImageKind::Png) => ("image/png", bytes.into()),
        Some(ImageKind::Jpeg) => ("image/jpeg", bytes.into()),
        Some(ImageKind::Gif) => ("image/gif", bytes.into()),
        Some(ImageKind::Webp) => ("image/webp", bytes.into()),
        None => {
            let mut reader = image::ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .map_err(|_| PasteError::Picture)?;
            reader.limits(decode_limits());
            let decoded = reader.decode().map_err(|_| PasteError::Picture)?;
            let mut png = Cursor::new(Vec::new());
            decoded
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(|_| PasteError::Picture)?;
            ("image/png", png.into_inner().into())
        }
    };
    let id = new_image_id();
    let data_uri = format!("data:{mime};base64,{}", STANDARD.encode(encoded.as_ref()));
    Ok(InlineImage {
        id,
        mime,
        bytes: encoded.len(),
        data_uri,
        name: None,
    })
}

/// A new placeholder id: random, or, if the system's randomness fails, a process-wide
/// counter with the time and process id, so two images never share one.
fn new_image_id() -> String {
    use std::fmt::Write as _;
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut raw = [0u8; 8];
    let mut id = String::from("img-");
    if getrandom::fill(&mut raw).is_ok() {
        for b in raw {
            let _ = write!(id, "{b:02x}");
        }
    } else {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let _ = write!(id, "{nanos:x}-{:x}-{n:x}", std::process::id());
    }
    id
}

/// Whether the `src="` at byte `at` of `html` belongs to an `<img>` tag, not to text. The
/// editor's HTML escapes `<` in text, so a raw `<img` only ever starts a tag.
fn in_img_tag(html: &str, at: usize) -> bool {
    at > 0
        && html.as_bytes()[at - 1].is_ascii_whitespace()
        && html[..at]
            .rfind('<')
            .is_some_and(|lt| html[lt..at].starts_with("<img") && !html[lt..at].contains('>'))
}

/// The next `src="nimbra-img:<id>"` of an `<img>` at or after `from`: where the
/// placeholder (after `src="`) starts, and its id. A placeholder typed as text never
/// matches.
fn next_placeholder(html: &str, from: usize) -> Option<(usize, &str)> {
    const SRC: &str = "src=\"";
    let needle = format!("{SRC}{REF_PREFIX}");
    let mut search = from;
    while let Some(rel) = html[search..].find(&needle) {
        let at = search + rel;
        let value = at + SRC.len();
        let id_start = value + REF_PREFIX.len();
        let id_len = html[id_start..]
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
            .count();
        if id_len > 0 && html[id_start + id_len..].starts_with('"') && in_img_tag(html, at) {
            return Some((value, &html[id_start..id_start + id_len]));
        }
        search = id_start;
    }
    None
}

/// Moves any `src="data:image/<kind>;base64,..."` images in `html` into `store` and
/// replaces their `src` with lightweight `nimbra-img:<id>` references plus a matching
/// `data-nimbra-img="<id>"` marker for the editor page.
pub fn ingest_data_images(html: &str, store: &mut HashMap<String, InlineImage>) -> String {
    const PREFIX: &str = "src=\"data:image/";
    if !html.contains(PREFIX) {
        return html.to_string();
    }
    let mut out = String::with_capacity(html.len());
    let mut pos = 0;
    let mut search = 0;
    while let Some(rel) = html[search..].find(PREFIX) {
        let at = search + rel;
        let value_start = at + "src=\"".len();
        let Some(len) = html[value_start..].find('"') else {
            break;
        };
        let value_end = value_start + len;
        search = value_end + 1;
        if !in_img_tag(html, at) {
            continue;
        }
        let url = &html[value_start..value_end];
        let existing = store
            .values()
            .find(|img| img.data_uri == url)
            .map(|img| img.id.clone());
        let id = existing.or_else(|| {
            let (mime, decoded) = decode_data_uri(url)?;
            let id = new_image_id();
            store.insert(
                id.clone(),
                InlineImage {
                    id: id.clone(),
                    mime,
                    bytes: decoded.len(),
                    data_uri: url.to_string(),
                    name: None,
                },
            );
            Some(id)
        });
        if let Some(id) = id {
            out.push_str(&html[pos..at]);
            out.push_str(&format!(
                "src=\"{REF_PREFIX}{id}\" data-nimbra-img=\"{id}\""
            ));
            pos = value_end + 1;
        }
    }
    out.push_str(&html[pos..]);
    out
}

/// Expands `nimbra-img:<id>` references in `html` back into `data:image/...;base64,...`
/// URLs for draft saving and sending, and drops editor-only `data-nimbra-img` attributes.
pub fn expand_inline_images(html: &str, store: &HashMap<String, InlineImage>) -> String {
    if !html.contains(REF_PREFIX) && !html.contains("data-nimbra-img=") {
        return html.to_string();
    }
    let mut out = String::with_capacity(html.len());
    let mut pos = 0;
    while let Some((value, id)) = next_placeholder(html, pos) {
        let end = value + REF_PREFIX.len() + id.len();
        if let Some(img) = store.get(id) {
            out.push_str(&html[pos..value]);
            out.push_str(&img.data_uri);
        } else {
            out.push_str(&html[pos..end]);
        }
        pos = end;
    }
    out.push_str(&html[pos..]);
    strip_marker_attrs(&out)
}

/// Drops the editor-only ` data-nimbra-img="<id>"` attributes of `<img>` tags.
fn strip_marker_attrs(html: &str) -> String {
    const MARKER: &str = " data-nimbra-img=\"";
    if !html.contains(MARKER) {
        return html.to_string();
    }
    let mut out = String::with_capacity(html.len());
    let mut pos = 0;
    let mut search = 0;
    while let Some(rel) = html[search..].find(MARKER) {
        let at = search + rel;
        let after = at + MARKER.len();
        let Some(end) = html[after..].find('"') else {
            break;
        };
        search = after + end + 1;
        let in_img = html[..at]
            .rfind('<')
            .is_some_and(|lt| html[lt..at].starts_with("<img") && !html[lt..at].contains('>'));
        if in_img {
            out.push_str(&html[pos..at]);
            pos = search;
        }
    }
    out.push_str(&html[pos..]);
    out
}

/// Decoded size in bytes of unique inline images currently referenced by `html`.
pub fn referenced_image_bytes(html: &str, store: &HashMap<String, InlineImage>) -> u64 {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut total = 0u64;
    let mut pos = 0;
    while let Some((value, id)) = next_placeholder(html, pos) {
        if seen.insert(id)
            && let Some(img) = store.get(id)
        {
            total = total.saturating_add(img.bytes as u64);
        }
        pos = value + REF_PREFIX.len() + id.len();
    }
    total
}

/// Whether `html` contains any inline image placeholder or embedded data image.
pub fn has_inline_images(html: &str) -> bool {
    next_placeholder(html, 0).is_some() || html.contains("src=\"data:image/")
}

fn decode_data_uri(url: &str) -> Option<(&'static str, Vec<u8>)> {
    url.strip_prefix("data:image/")
        .and_then(|r| r.split_once(";base64,"))
        .and_then(|(kind, data)| {
            let mime = match kind.to_ascii_lowercase().as_str() {
                "png" => "image/png",
                "jpeg" | "jpg" => "image/jpeg",
                "gif" => "image/gif",
                "webp" => "image/webp",
                _ => return None,
            };
            Some((mime, STANDARD.decode(data).ok()?))
        })
}

/// Whether a clipboard holding image data is really a copy of text, to paste as text.
///
/// Word, Excel, Numbers, Pages and Keynote put a picture of the selection (PNG, TIFF or
/// PDF) beside its HTML or text, so image data alone does not make a picture paste. A
/// paste is a picture only when the clipboard has no HTML with visible text and no plain
/// text other than a lone URL (browsers' "Copy Image" adds the image's address). Copied
/// files (file URLs, from Finder, Explorer or a file manager) are checked before this and
/// always win. `editor.html`'s paste handler follows the same rule.
pub fn is_text_paste(html: Option<&str>, text: Option<&str>) -> bool {
    html.is_some_and(html_has_text) || text.is_some_and(|t| !t.trim().is_empty() && !is_lone_url(t))
}

fn is_lone_url(text: &str) -> bool {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    ["http://", "https://", "file:", "data:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
        && !text.chars().any(char::is_whitespace)
}

/// Whether `html` shows any text: outside tags, comments and `<style>`, `<script>` and
/// `<title>` blocks, with `&nbsp;` as a space.
fn html_has_text(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    let mut rest = lower.as_str();
    loop {
        let Some(lt) = rest.find('<') else {
            return has_text(rest);
        };
        if has_text(&rest[..lt]) {
            return true;
        }
        let tag = &rest[lt..];
        let skip_to = if tag.starts_with("<!--") {
            tag.find("-->").map(|e| e + 3)
        } else if let Some(name) = ["style", "script", "title"]
            .into_iter()
            .find(|n| tag[1..].starts_with(n))
        {
            let close = format!("</{name}");
            tag.find(&close)
                .and_then(|c| tag[c..].find('>').map(|e| c + e + 1))
        } else {
            tag.find('>').map(|e| e + 1)
        };
        match skip_to {
            Some(n) => rest = &tag[n..],
            None => return false,
        }
    }
}

fn has_text(segment: &str) -> bool {
    segment
        .replace("&nbsp;", " ")
        .chars()
        .any(|c| !c.is_whitespace() && c != '\u{a0}')
}

/// Reads files or raw image bytes from the system clipboard, or `None` when the paste is
/// text (see `is_text_paste`) or holds nothing to insert.
///
/// On macOS this reads `NSPasteboard` directly because GPUI's `Pasteboard::read` returns
/// early when `public.utf8-plain-text` is present, which hides images copied from browsers
/// that also put the image URL or alt text on the pasteboard.
pub fn read_clipboard(cx: &gpui::App) -> Option<ClipboardMedia> {
    #[cfg(target_os = "macos")]
    {
        let _ = cx;
        read_macos_pasteboard()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let item = cx.read_from_clipboard()?;
        for entry in item.entries() {
            if let gpui::ClipboardEntry::ExternalPaths(paths) = entry
                && !paths.paths().is_empty()
            {
                return Some(ClipboardMedia::Files(paths.paths().to_vec()));
            }
        }
        let text: String = item
            .entries()
            .iter()
            .filter_map(|entry| match entry {
                gpui::ClipboardEntry::String(s) => Some(s.text().as_str()),
                _ => None,
            })
            .collect();
        if is_text_paste(item.html(), Some(&text)) {
            return None;
        }
        for entry in item.entries() {
            if let gpui::ClipboardEntry::Image(image) = entry
                && !image.bytes.is_empty()
            {
                return Some(ClipboardMedia::Image(image.bytes.clone()));
            }
        }
        None
    }
}

#[cfg(target_os = "macos")]
fn read_macos_pasteboard() -> Option<ClipboardMedia> {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use std::ffi::CStr;
    use std::os::raw::c_char;

    const UTF8: usize = 4;
    unsafe fn ns_string(text: &str) -> *mut AnyObject {
        // SAFETY: an NSString made from the bytes and length of a valid UTF-8 str, then
        // autoreleased.
        unsafe {
            let s: *mut AnyObject = msg_send![class!(NSString), alloc];
            let s: *mut AnyObject = msg_send![s,
                initWithBytes: text.as_ptr().cast::<std::ffi::c_void>(),
                       length: text.len(),
                     encoding: UTF8];
            msg_send![s, autorelease]
        }
    }

    objc2::rc::autoreleasepool(|_| {
        // SAFETY: main thread AppKit calls against NSPasteboard.generalPasteboard with null
        // checks on every returned pointer and slices copied out before pool drain.
        unsafe {
            let pb: *mut AnyObject = msg_send![class!(NSPasteboard), generalPasteboard];
            if pb.is_null() {
                return None;
            }
            // 1. Copied files from Finder (public.file-url).
            let classes: *mut AnyObject =
                msg_send![class!(NSArray), arrayWithObject: class!(NSURL)];
            let key = ns_string("NSPasteboardURLReadingFileURLsOnlyKey");
            let yes: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: true];
            let opts: *mut AnyObject =
                msg_send![class!(NSDictionary), dictionaryWithObject: yes, forKey: key];
            let urls: *mut AnyObject = msg_send![pb, readObjectsForClasses: classes, options: opts];
            if !urls.is_null() {
                let count: usize = msg_send![urls, count];
                let mut paths = Vec::new();
                for i in 0..count {
                    let url: *mut AnyObject = msg_send![urls, objectAtIndex: i];
                    if url.is_null() {
                        continue;
                    }
                    let is_file: bool = msg_send![url, isFileURL];
                    if !is_file {
                        continue;
                    }
                    let path: *mut AnyObject = msg_send![url, path];
                    if path.is_null() {
                        continue;
                    }
                    let utf8: *const c_char = msg_send![path, UTF8String];
                    if !utf8.is_null() {
                        let s = CStr::from_ptr(utf8).to_string_lossy().into_owned();
                        if !s.is_empty() {
                            paths.push(PathBuf::from(s));
                        }
                    }
                }
                if !paths.is_empty() {
                    return Some(ClipboardMedia::Files(paths));
                }
            }

            // 2. Text with a picture of it beside (Word, Excel, iWork): pasted as text.
            let string_for = |uti: &str| -> Option<String> {
                let s: *mut AnyObject = msg_send![pb, stringForType: ns_string(uti)];
                if s.is_null() {
                    return None;
                }
                let utf8: *const c_char = msg_send![s, UTF8String];
                (!utf8.is_null()).then(|| CStr::from_ptr(utf8).to_string_lossy().into_owned())
            };
            let html = string_for("public.html");
            let text = string_for("public.utf8-plain-text");
            if is_text_paste(html.as_deref(), text.as_deref()) {
                return None;
            }

            // 3. Raw image data (screenshots, browser "Copy Image", image editors).
            for uti in [
                "public.png",
                "public.jpeg",
                "com.compuserve.gif",
                "org.webmproject.webp",
                "public.tiff",
            ] {
                let data: *mut AnyObject = msg_send![pb, dataForType: ns_string(uti)];
                if data.is_null() {
                    continue;
                }
                let len: usize = msg_send![data, length];
                if len == 0 {
                    continue;
                }
                let ptr: *const std::ffi::c_void = msg_send![data, bytes];
                if !ptr.is_null() {
                    let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), len).to_vec();
                    return Some(ClipboardMedia::Image(bytes));
                }
            }
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_png() -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        let mut buf = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut buf, image::ImageFormat::Png)
            .unwrap();
        buf.into_inner()
    }

    fn tiny_tiff() -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 128, 255, 255]));
        let mut buf = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut buf, image::ImageFormat::Tiff)
            .unwrap();
        buf.into_inner()
    }

    #[test]
    fn prepare_image_keeps_png_and_converts_tiff_to_png() {
        let png = tiny_png();
        let kept = prepare_image(&png).unwrap();
        assert_eq!(kept.mime, "image/png");
        assert_eq!(kept.bytes, png.len());
        assert!(kept.data_uri.starts_with("data:image/png;base64,"));

        let tiff = tiny_tiff();
        let converted = prepare_image(&tiff).unwrap();
        assert_eq!(converted.mime, "image/png");
        assert!(converted.data_uri.starts_with("data:image/png;base64,"));
        let decoded = STANDARD
            .decode(
                converted
                    .data_uri
                    .strip_prefix("data:image/png;base64,")
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(sniff(&decoded), Some(ImageKind::Png));
    }

    #[test]
    fn ingest_expand_and_size_round_trip() {
        let png = tiny_png();
        let b64 = STANDARD.encode(&png);
        let original = format!(
            "<p>Hello</p><img src=\"data:image/png;base64,{b64}\"><img src=\"data:image/png;base64,{b64}\">"
        );
        let mut store = HashMap::new();
        let compact = ingest_data_images(&original, &mut store);
        assert_eq!(store.len(), 1, "duplicate image stored once");
        assert!(compact.contains(REF_PREFIX));
        assert!(!compact.contains("data:image/"));
        assert!(has_inline_images(&compact));
        assert_eq!(referenced_image_bytes(&compact, &store), png.len() as u64);

        let expanded = expand_inline_images(&compact, &store);
        assert_eq!(expanded, original);
        assert!(!expanded.contains("data-nimbra-img"));

        // After the user deletes the image from the editor, size drops to 0.
        assert_eq!(referenced_image_bytes("<p>Hello</p>", &store), 0);
    }

    #[test]
    fn image_paths_are_detected_case_insensitively() {
        assert!(is_image_path(Path::new("/tmp/shot.PNG")));
        assert!(is_image_path(Path::new("/tmp/photo.jpeg")));
        assert!(is_image_path(Path::new("/tmp/scan.tiff")));
        assert!(!is_image_path(Path::new("/tmp/report.pdf")));
        assert!(!is_image_path(Path::new("/tmp/archive.zip")));
    }

    #[test]
    fn split_pasted_paths_separates_image_files_from_attachments_and_dirs() {
        let dir = std::env::temp_dir().join(format!("nimbra-paste-test-{}", new_image_id()));
        let sub = dir.join("folder");
        std::fs::create_dir_all(&sub).unwrap();
        let img = dir.join("shot.png");
        let pdf = dir.join("doc.pdf");
        std::fs::write(&img, tiny_png()).unwrap();
        std::fs::write(&pdf, b"%PDF-1.4").unwrap();

        let (images, files) = split_pasted_paths(vec![img.clone(), pdf.clone(), sub.clone()]);
        assert_eq!(images, vec![img.clone()]);
        assert_eq!(files, vec![pdf.clone(), sub]);

        let pasted = prepare_pasted_files(vec![img.clone(), pdf.clone()], 0).unwrap();
        assert_eq!(pasted.images.len(), 1);
        assert_eq!(pasted.attach, vec![pdf]);
        // Refused before reading when the space left is smaller than the file.
        let full = mail::ATTACHMENT_LIMIT - 4;
        assert_eq!(
            prepare_pasted_files(vec![img.clone()], full).unwrap_err(),
            PasteError::TooLarge
        );
        let _ = std::fs::remove_dir_all(&dir);
        // A file gone since the copy is left for `attach_files`, which reports it.
        let gone = prepare_pasted_files(vec![img.clone()], 0).unwrap();
        assert!(gone.images.is_empty());
        assert_eq!(gone.attach, vec![img]);
        assert_eq!(
            read_capped(&dir.join("shot.png"), 100),
            Err(PasteError::File)
        );
    }

    #[test]
    fn unreadable_pictures_are_a_picture_error() {
        assert_eq!(prepare_image(b"").unwrap_err(), PasteError::Picture);
        assert_eq!(
            prepare_image(b"not an image").unwrap_err(),
            PasteError::Picture
        );
        assert_eq!(
            prepare_pasted_image(&tiny_png(), mail::ATTACHMENT_LIMIT).unwrap_err(),
            PasteError::TooLarge
        );
    }

    #[test]
    fn image_ids_are_unique() {
        let ids: HashSet<String> = (0..100).map(|_| new_image_id()).collect();
        assert_eq!(ids.len(), 100);
    }

    #[test]
    fn placeholders_typed_as_text_are_left_alone() {
        let png = tiny_png();
        let mut store = HashMap::new();
        let compact = ingest_data_images(
            &format!(
                "<img src=\"data:image/png;base64,{}\">",
                STANDARD.encode(&png)
            ),
            &mut store,
        );
        let id = store.keys().next().unwrap().clone();
        let typed = format!("<p>src=\"nimbra-img:{id}\" data-nimbra-img=\"{id}\"</p>");
        assert_eq!(referenced_image_bytes(&typed, &store), 0);
        assert!(!has_inline_images(&typed));
        assert_eq!(expand_inline_images(&typed, &store), typed);
        assert_eq!(ingest_data_images(&typed, &mut store), typed);

        let both = format!("{typed}{compact}");
        assert_eq!(referenced_image_bytes(&both, &store), png.len() as u64);
        let expanded = expand_inline_images(&both, &store);
        assert!(expanded.starts_with(&typed));
        assert!(expanded.ends_with(&format!("<img src=\"{}\">", store[&id].data_uri)));
    }

    #[test]
    fn office_copies_paste_as_text_and_pictures_as_pictures() {
        // Word or Excel: HTML with text beside the picture of it.
        let word = "<html><head><style>p { margin: 0 }</style></head><body><!--StartFragment--><p>Q3 numbers</p><!--EndFragment--></body></html>";
        assert!(is_text_paste(Some(word), Some("Q3 numbers")));
        // Numbers or Pages: text (and RTF) only.
        assert!(is_text_paste(None, Some("Total\t42")));
        // A screenshot: nothing but the picture.
        assert!(!is_text_paste(None, None));
        assert!(!is_text_paste(Some(""), Some("  ")));
        // A browser's "Copy Image": an <img> and its address.
        assert!(!is_text_paste(
            Some("<meta charset='utf-8'><img src=\"https://example.com/a.png\" alt=\"\">"),
            Some("https://example.com/a.png")
        ));
        assert!(!is_text_paste(Some("<p>&nbsp;</p>"), None));
        assert!(is_text_paste(None, Some("see https://example.com")));
    }
}
