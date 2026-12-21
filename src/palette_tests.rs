//! The command palette, as a user does it: ⌘K, words typed, Return on the first row.

use super::*;
use crate::app::app_tests::{asked_of, launched_with, open_the_top, rows, wait};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

/// An account whose inbox has `w1`, and whose older mail, out of the inbox, has `old`.
fn server() -> Arc<Fake> {
    let fake = Fake::new("me@work.example");
    fake.add(Fake::thread("w1", &["INBOX"], 2_000));
    fake.add(Fake::thread("old", &[], 1_000));
    fake
}

/// ⌘K, `words` typed: what the first row does.
fn palette(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, words: &str) -> PaletteRun {
    cx.simulate_keystrokes("secondary-k");
    cx.simulate_input(words);
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        nimbra.palette_rows.first().expect("a row").run.clone()
    })
}

#[test]
fn a_command_found_by_its_name_runs_on_return() {
    let work = server();
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    open_the_top(cx);
    assert_eq!(
        palette(&nimbra, cx, "star"),
        PaletteRun::Command("toggle-star")
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(
        !nimbra.read_with(cx, |n, _| n.palette),
        "the palette closes"
    );
    assert_eq!(asked_of(&work, "w1"), ["Star"]);
    assert_eq!(rows(&nimbra, cx), ["w1+"]);
}

#[test]
fn a_mailbox_found_by_its_name_opens_on_return() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    palette(&nimbra, cx, "sent");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == View::Sent));
}

#[test]
fn words_no_command_has_search_the_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server()]);
    assert_eq!(
        palette(&nimbra, cx, "Subject old"),
        PaletteRun::Search("Subject old".into())
    );
    cx.simulate_keystrokes("enter");
    wait(cx, Duration::from_secs(1));
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == View::Search));
    assert_eq!(rows(&nimbra, cx), ["old"]);
}
