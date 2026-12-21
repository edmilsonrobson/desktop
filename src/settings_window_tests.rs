//! The Settings window, driven as a user does from the keyboard (`settings_keys`): opened
//! with ⌘, from the app, its sections stepped through, its controls focused and pressed.

use super::*;
use crate::app::app_tests::{launched_with, sent, server_with, undo_time, wait, write_new};
use gpui::{VisualTestContext, WindowHandle};

/// ⌘, in the app's window: the Settings window.
fn open_settings(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<SettingsWindow> {
    cx.simulate_keystrokes("secondary-,");
    cx.run_until_parked();
    nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens")
}

/// Keys pressed in the Settings window.
fn keys(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, keys: &str) {
    cx.cx.simulate_keystrokes(settings.into(), keys);
    cx.run_until_parked();
}

/// The section shown.
fn section(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> SharedString {
    settings
        .read_with(cx, |settings, _| settings.tab.label())
        .expect("the Settings window is open")
}

/// The control `id` focused, as Tab would leave it, then `key` pressed and let go. GPUI
/// presses a focused control as Return or Space comes back up, and test keystrokes only
/// go down.
fn press(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    id: impl Into<gpui::ElementId>,
    key: &'static str,
) {
    settings
        .update(cx, |settings, window, cx| {
            let focus = settings.stops.handle(id, cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, key);
    release(settings, cx, key);
}

fn release(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, key: &'static str) {
    let up = gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// `key` repeating as it is held down (a key-down the system sends again and again).
fn hold(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, key: &'static str) {
    let down = gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
        is_held: true,
        prefer_character_input: false,
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyDown(down), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// ⌘F or Ctrl+F, then `query` typed in the search field.
fn search_for(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, query: &str) {
    keys(settings, cx, "secondary-f");
    cx.cx.simulate_input(settings.into(), query);
    cx.run_until_parked();
}

/// Whether the search field has the keyboard.
fn in_search(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> bool {
    settings
        .update(cx, |s, window, cx| {
            s.sidebar_search
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        })
        .expect("the Settings window is open")
}

/// Whether the sections have the keyboard.
fn in_sections(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> bool {
    settings
        .update(cx, |s, window, _| s.sidebar_focus.is_focused(window))
        .expect("the Settings window is open")
}

/// The settings saved on disk.
fn saved() -> crate::settings::Settings {
    crate::settings::flush();
    crate::settings::load()
}

#[test]
fn settings_open_on_the_sections_and_the_search_key_reaches_the_field() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // As before search: the sections have the keyboard, and ↓ and ↑ step through them.
    assert!(in_sections(settings, cx));
    keys(settings, cx, "down");
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    keys(settings, cx, "up");
    assert_eq!(section(settings, cx), Tab::General.label());
    search_for(settings, cx, "undo");
    assert!(in_search(settings, cx));
    settings
        .read_with(cx, |settings, cx| {
            assert_eq!(settings.sidebar_search.read(cx).text(), "undo");
        })
        .unwrap();
    // Escape clears the query and gives the sections the keyboard again.
    keys(settings, cx, "escape");
    assert!(in_sections(settings, cx));
    assert!(
        settings
            .read_with(cx, |s, cx| s.sidebar_search.read(cx).text().is_empty())
            .unwrap()
    );
    keys(settings, cx, "down");
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    // Shift-Tab from the sections reaches the field, Tab from it the sections.
    keys(settings, cx, "shift-tab");
    assert!(in_search(settings, cx));
    keys(settings, cx, "tab");
    assert!(in_sections(settings, cx));
    // From a control on the page too, the section staying.
    keys(settings, cx, "tab");
    assert!(!in_sections(settings, cx) && !in_search(settings, cx));
    keys(settings, cx, "secondary-f");
    assert!(in_search(settings, cx));
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    // Again in the field: its query selected, so typing replaces it.
    cx.cx.simulate_input(settings.into(), "zzz");
    search_for(settings, cx, "undo");
    settings
        .read_with(cx, |settings, cx| {
            assert_eq!(settings.sidebar_search.read(cx).text(), "undo");
        })
        .unwrap();
}

#[test]
fn the_search_key_waits_while_a_dialog_is_open_or_a_key_is_typed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, window, cx| {
            s.show(Tab::Shortcuts, None, cx);
            s.start_record("next", window, cx);
        })
        .unwrap();
    cx.run_until_parked();
    keys(settings, cx, "secondary-f");
    assert!(!in_search(settings, cx));
    settings
        .update(cx, |s, _, cx| {
            s.end_record(cx);
            s.confirm_reset_shortcuts = true;
            cx.notify();
        })
        .unwrap();
    cx.run_until_parked();
    keys(settings, cx, "secondary-f");
    assert!(!in_search(settings, cx));
}

#[test]
fn down_in_the_empty_field_goes_to_the_first_section() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "down down");
    assert_eq!(section(settings, cx), Tab::DRAWN[2].label());
    keys(settings, cx, "secondary-f down");
    assert!(in_sections(settings, cx));
    assert_eq!(section(settings, cx), Tab::General.label());
    // The arrows go on through the sections from there.
    keys(settings, cx, "down");
    assert_eq!(section(settings, cx), Tab::Accounts.label());
    // And ↑ from the first section goes back up to the field, the section left as it is.
    keys(settings, cx, "up");
    assert_eq!(section(settings, cx), Tab::General.label());
    assert!(in_sections(settings, cx));
    keys(settings, cx, "up");
    assert!(in_search(settings, cx));
    assert_eq!(section(settings, cx), Tab::General.label());
}

#[test]
fn down_and_up_move_between_the_field_and_the_results() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let at = |cx: &mut VisualTestContext| settings.read_with(cx, |s, _| s.search_at).unwrap();
    search_for(settings, cx, "appearance");
    assert_eq!(at(cx), None);
    keys(settings, cx, "down");
    assert_eq!(at(cx), Some(0));
    keys(settings, cx, "down");
    assert_eq!(at(cx), Some(1));
    keys(settings, cx, "up up");
    assert_eq!(at(cx), None);
    // Still typing in the field, on its query.
    assert!(in_search(settings, cx));
    keys(settings, cx, "up");
    assert_eq!(at(cx), None);
    let count = settings
        .read_with(cx, |s, cx| s.available_hits(cx).len())
        .unwrap();
    for _ in 0..count + 2 {
        keys(settings, cx, "down");
    }
    assert_eq!(at(cx), Some(count - 1));
}

#[test]
fn sidebar_search_reveals_the_selected_control_without_changing_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let before = nimbra.read_with(cx, |n, _| n.settings.conversations);
    search_for(settings, cx, "appearance");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-result-conversations").is_some());
    assert_eq!(section(settings, cx), Tab::General.label());
    // Narrow the results to a control well below the top of the page.
    scx.simulate_input(" threads");
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    settle(&mut scx, 3);
    assert_eq!(section(settings, cx), Tab::Appearance.label());
    let row = scx.debug_bounds("conversations").unwrap();
    settings
        .update(cx, |s, window, cx| {
            assert!(s.sidebar_search.read(cx).text().is_empty());
            assert!(s.stops.handle("conversations", cx).is_focused(window));
            let view = s.stops.scroll.bounds();
            assert!(
                row.top() >= view.top() && row.bottom() <= view.bottom(),
                "{row:?} outside {view:?}"
            );
        })
        .unwrap();
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.settings.conversations),
        before
    );
}

#[test]
fn return_held_on_a_result_never_flips_the_switch_it_lands_on() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let before = nimbra.read_with(cx, |n, _| n.settings.conversations);
    search_for(settings, cx, "appearance threads");
    keys(settings, cx, "enter");
    settle(&mut scx, 2);
    // The key stays down: the system repeats it on the switch now focused, then lets go.
    for _ in 0..4 {
        hold(settings, cx, "enter");
    }
    release(settings, cx, "enter");
    settle(&mut scx, 2);
    settings
        .update(cx, |s, window, cx| {
            assert!(s.stops.handle("conversations", cx).is_focused(window));
        })
        .unwrap();
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.settings.conversations),
        before
    );
    // A fresh press is the person's own, and flips it.
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.settings.conversations),
        !before
    );
}

#[test]
fn the_search_clear_button_is_a_keyboard_stop() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    search_for(settings, cx, "dark");
    keys(settings, cx, "tab");
    settings
        .update(cx, |s, window, cx| {
            assert!(
                s.stops
                    .handle("settings-search-clear", cx)
                    .is_focused(window)
            );
        })
        .unwrap();
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert!(in_search(settings, cx));
    assert!(
        settings
            .read_with(cx, |s, cx| s.sidebar_search.read(cx).text().is_empty())
            .unwrap()
    );
}

#[test]
fn sidebar_search_clicks_clear_and_reveal_disabled_sound() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let sound = nimbra.update(cx, |n, _| {
        n.settings.notifications = false;
        n.settings.notify_sound
    });
    search_for(settings, cx, "zzzzzzz");
    keys(settings, cx, "enter");
    assert!(scx.debug_bounds("settings-search-empty").is_some());
    keys(settings, cx, "escape");
    assert_eq!(section(settings, cx), Tab::General.label());
    assert!(scx.debug_bounds("settings-search-empty").is_none());
    search_for(settings, cx, "threads");
    let clear = scx.debug_bounds("settings-search-clear").unwrap();
    scx.simulate_click(clear.center(), gpui::Modifiers::none());
    scx.simulate_input("audio");
    settle(&mut scx, 2);
    let result = scx.debug_bounds("settings-result-sound").unwrap();
    scx.simulate_click(result.center(), gpui::Modifiers::none());
    settle(&mut scx, 2);
    assert_eq!(section(settings, cx), Tab::Notifications.label());
    settings
        .update(cx, |s, window, cx| {
            assert!(s.stops.handle("sound", cx).is_focused(window));
        })
        .unwrap();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.settings.notifications);
        assert_eq!(n.settings.notify_sound, sound);
    });
}

#[test]
fn sidebar_search_reveals_the_preview_parent_even_when_the_switch_is_hidden() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    for (density, own_line) in [
        (Density::Compact, false),
        (Density::Default, false),
        (Density::Default, true),
    ] {
        nimbra.update(cx, |n, cx| {
            n.look.density = density;
            n.settings.subject_own_line = own_line;
            cx.notify();
        });
        let field = scx.debug_bounds("settings-search").unwrap();
        scx.simulate_click(field.center(), gpui::Modifiers::none());
        scx.simulate_input("preview");
        keys(settings, cx, "enter");
        settle(&mut scx, 2);
        settings
            .update(cx, |s, window, cx| {
                assert!(s.stops.handle(("density", 0usize), cx).is_focused(window));
            })
            .unwrap();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.look.density, density);
            assert_eq!(n.settings.subject_own_line, own_line);
        });
    }
}

#[test]
fn sidebar_search_omits_unavailable_settings_before_opening_their_section() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    search_for(settings, cx, "appearance");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-result-account-colors").is_none());
    assert!(
        scx.debug_bounds("settings-result-unread-stand-out")
            .is_some()
    );
    keys(settings, cx, "escape");
    search_for(settings, cx, "remote images");
    keys(settings, cx, "enter");
    settle(&mut scx, 2);
    assert_eq!(section(settings, cx), Tab::Reading.label());
    settings
        .update(cx, |s, window, cx| {
            assert!(s.stops.handle("images", cx).is_focused(window));
        })
        .unwrap();
}

#[test]
fn sidebar_search_tracks_sender_name_and_signature_availability() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    search_for(settings, cx, "composing");
    let mut check = |name: bool, signatures: bool| {
        settle(&mut scx, 2);
        assert_eq!(
            scx.debug_bounds("settings-result-sender-name").is_some(),
            name
        );
        assert_eq!(
            scx.debug_bounds("settings-result-signatures-by-address")
                .is_some(),
            signatures
        );
    };
    check(true, false);
    // Keep the same query as the account changes from IMAP to Gmail.
    nimbra.update(cx, |n, cx| {
        let account = &mut n.settings.accounts[0];
        account.servers = None;
        account.own.gmail_signature = "Best wishes".into();
        cx.notify();
    });
    check(false, true);
    nimbra.update(cx, |n, cx| {
        n.settings
            .import_gmail_signature(&ids[0], "me@work.example", "Best wishes")
            .unwrap();
        cx.notify();
    });
    check(false, false);
    nimbra.update(cx, |n, cx| {
        n.settings.accounts[0].aliases.push(crate::settings::Alias {
            address: "alias@work.example".into(),
            ..Default::default()
        });
        cx.notify();
    });
    check(false, true);
}

#[test]
fn sidebar_search_reaches_shortcuts_hidden_by_a_previous_filter() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    settings
        .update(cx, |s, _, cx| {
            s.sc_search
                .update(cx, |input, cx| input.set("unmatched".into(), 0, cx));
        })
        .unwrap();
    search_for(settings, cx, "next conversation");
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    settle(&mut scx, 2);
    settings
        .update(cx, |s, window, cx| {
            assert!(s.tab == Tab::Shortcuts);
            assert!(s.sc_search.read(cx).text().is_empty());
            assert!(s.stops.handle(keys_stop("next"), cx).is_focused(window));
            assert!(s.stops.revealed());
            assert!(s.record.is_none());
        })
        .unwrap();
}

#[test]
fn sidebar_search_leaves_an_account_page_and_skips_disabled_accounts() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(
        &mut app,
        &[
            server_with("me@work.example", "w1"),
            server_with("me@home.example", "h1"),
        ],
    );
    nimbra.update(cx, |n, _| {
        n.settings.off_accounts.insert(ids[0].clone());
    });
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    settings
        .update(cx, |s, _, cx| {
            s.show(Tab::Accounts, None, cx);
            s.open_account_page(Some(ids[1].clone()));
        })
        .unwrap();
    settle(&mut scx, 2);
    for (query, target) in [
        ("nickname", "edit-account"),
        ("choose a picture", "account-photo"),
    ] {
        let field = scx.debug_bounds("settings-search").unwrap();
        scx.simulate_click(field.center(), gpui::Modifiers::none());
        scx.simulate_input(query);
        keys(settings, cx, "enter");
        settle(&mut scx, 2);
        settings
            .update(cx, |s, window, cx| {
                assert!(s.editing_account.is_none());
                assert!(
                    s.stops.handle((target, 1usize), cx).is_focused(window),
                    "{query}"
                );
                assert!(s.stops.revealed());
            })
            .unwrap();
    }
}

/// A Settings with much to show: three accounts in two Spaces (the one shown Microsoft,
/// one with an alias, one Gmail), notifications and the badge on. Its accounts' ids.
fn rich_settings(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let (one, ids, nimbra, cx, _, _) = crate::app::spaces_tests::launched_in_spaces(app);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        n.settings.notifications = true;
        n.settings.dock_badge = true;
        let account = |n: &mut Nimbra, id: &String| {
            n.settings
                .accounts
                .iter()
                .position(|a| &a.id == id)
                .unwrap()
        };
        let alias = account(n, &ids[1]);
        n.settings.accounts[alias]
            .aliases
            .push(crate::settings::Alias {
                address: "alias@work.example".into(),
                ..Default::default()
            });
        // Signed in with Google: no servers of its own.
        let gmail = account(n, &ids[2]);
        n.settings.accounts[gmail].servers = None;
        cx.notify();
    });
    cx.run_until_parked();
    (one, ids, nimbra, cx)
}

/// Every search entry available now chosen in turn: its page shown, its control focused
/// and drawn there. The ids of the entries that weren't available.
fn sweep_search_destinations(
    settings: WindowHandle<SettingsWindow>,
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> std::collections::BTreeSet<&'static str> {
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let mut skipped = std::collections::BTreeSet::new();
    for tab in Tab::DRAWN {
        for entry in settings_metadata::all().filter(|s| s.tab == tab) {
            if !nimbra.read_with(cx, |n, _| entry.is_available(n)) {
                skipped.insert(entry.id);
                continue;
            }
            settings
                .update(cx, |s, _, cx| s.choose_result(entry, false, cx))
                .unwrap();
            settle(&mut scx, 2);
            settings
                .update(cx, |s, window, cx| {
                    assert!(s.tab == tab, "wrong page for {}", entry.id);
                    assert!(
                        s.stops
                            .handle(entry.target(s.owner.read(cx)), cx)
                            .is_focused(window),
                        "no focus for {}",
                        entry.id
                    );
                    // A focus handle can exist even when no control was drawn for it.
                    assert!(s.stops.revealed(), "missing search target for {}", entry.id);
                })
                .unwrap();
        }
    }
    skipped
}

#[test]
fn every_available_search_destination_has_a_control_on_its_page() {
    let plain = {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = launched_with(
            &mut app,
            &[
                server_with("me@work.example", "w1"),
                server_with("me@home.example", "h1"),
            ],
        );
        let settings = open_settings(&nimbra, cx);
        sweep_search_destinations(settings, &nimbra, cx)
    };
    // Gmail-only, alias, Microsoft and Spaces entries too.
    let rich = {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = rich_settings(&mut app);
        let settings = open_settings(&nimbra, cx);
        sweep_search_destinations(settings, &nimbra, cx)
    };
    let never: Vec<_> = plain.intersection(&rich).collect();
    // Entries that need a state neither fixture has (another system, an assistant
    // connected, a key typed): listed, so a change to them shows in the test's output.
    eprintln!("search entries no fixture reaches: {never:?}");
    for id in [
        "mailbox-trash",
        "mailbox-archive",
        "badge-spaces",
        "mute-spaces",
    ] {
        assert!(!rich.contains(id), "{id} is reached in the rich fixture");
    }
}

#[test]
fn every_titled_row_drawn_is_in_search() {
    use crate::i18n::{self, Os};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = rich_settings(&mut app);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    settle(&mut scx, 2);
    let mut drawn = std::collections::BTreeSet::new();
    let mut look =
        |scx: &mut VisualTestContext,
         go: &dyn Fn(&mut SettingsWindow, &mut Context<SettingsWindow>)| {
            settings
                .update(scx, |s, _, cx| {
                    go(s, cx);
                    cx.notify();
                })
                .unwrap();
            settle(scx, 3);
            drawn.extend(take_drawn_titles());
        };
    // Every section, every account's page, and the pages under a section.
    for tab in Tab::DRAWN {
        look(&mut scx, &|s, cx| s.show(tab, None, cx));
    }
    for id in &ids {
        look(&mut scx, &|s, cx| {
            s.show(Tab::Accounts, None, cx);
            s.open_account_page(Some(id.clone()));
        });
    }
    look(&mut scx, &|s, cx| {
        s.show(Tab::Privacy, None, cx);
        s.blocked_page = true;
    });
    look(&mut scx, &|s, cx| {
        s.show(Tab::Assistants, None, cx);
        s.activity_page = true;
    });
    // Titles drawn that are no setting of their own.
    const NOT_SEARCHABLE: &[&str] = &[
        // Gmail's one mailbox behavior: found by the plural, which starts with it.
        "settings-mailbox-behavior",
        // Groups whose every row is in search, by the group's own word too.
        "settings-backup",
        "settings-smime",
        // The account's own address in Addresses and Signatures: an item of their lists.
        "settings-addresses-account",
        // Files on this computer's one row, drawn once the assistants' settings are read:
        // found through its group, whose words are its words too.
        "settings-assistants-files-label",
        // Clear activity is on Assistants' activity page, which search doesn't open; the
        // page's link is found.
        "settings-assistants-clear",
        // Explanations beside the controls, no setting of their own.
        "settings-ai-facts",
        "settings-assistants-facts",
        // Sizes of the mail kept here, shown beside Keep mail.
        "settings-mail-here",
        "settings-account-storage-here",
        // What an empty list says in place of its items.
        "settings-assistants-loading",
        "settings-assistants-no-activity",
        "settings-blocked-none",
        "settings-images-from-none",
        "settings-signature-none",
        // The same words as list items drawn as titles: Gmail's All Mail among an
        // account's folders, "Done" among the swipe actions and the views, and "Reading"
        // among Shortcuts' groups (each section is found by its name anyway).
        "settings-mailbox-all-mail",
        "settings-custom-done",
        "settings-tab-reading",
    ];
    let language = i18n::language();
    let text = |key: &str| i18n::lookup_in(language, key).map(|text| text.to_string());
    let registered: std::collections::BTreeSet<String> = settings_metadata::all()
        .filter_map(|setting| text(setting.label))
        .collect();
    let allowed: std::collections::BTreeSet<String> = NOT_SEARCHABLE
        .iter()
        .map(|key| text(key).unwrap_or_else(|| panic!("no message {key}")))
        .collect();
    let mut missing = Vec::new();
    for (key, variables) in i18n::tests::entries(language, Os::CURRENT) {
        // Settings' own messages: other ones drawn as a title are a list's items (the
        // views, the swipe actions). A title with a name or a count in it is no fixed text.
        if !key.starts_with("settings-") || variables.iter().any(|v| v != "os") {
            continue;
        }
        if let Some(title) = text(&key)
            && drawn.contains(&title)
            && !registered.contains(&title)
            && !allowed.contains(&title)
        {
            missing.push(key);
        }
    }
    assert!(
        missing.is_empty(),
        "drawn as a title but not in search (declare them with setting!): {missing:#?}"
    );
    // The check sees the pages: plain titles from an account's page were drawn (an IMAP
    // account's mailbox behaviors, Gmail's one).
    for key in [
        "settings-mailbox-trash",
        "settings-mailbox-behavior",
        "settings-account-avatar-color",
    ] {
        assert!(drawn.contains(&text(key).unwrap()), "{key} was not drawn");
    }
}

#[test]
fn narrowing_settings_focuses_the_account_pages_back_link() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(crate::ui::to_screen(480.), gpui::px(620.)));
    settle(&mut scx, 2);
    settings
        .update(cx, |s, window, cx| {
            assert!(s.editing_account.is_some());
            assert!(s.stops.handle("settings-back", cx).is_focused(window));
            assert!(s.stops.revealed());
        })
        .unwrap();
    // The first Return goes back to Accounts, the next to the section list.
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert!(
        settings
            .read_with(cx, |s, _| s.editing_account.is_none())
            .unwrap()
    );
    assert!(scx.debug_bounds("settings-search").is_none());
    keys(settings, cx, "enter");
    release(settings, cx, "enter");
    assert!(scx.debug_bounds("settings-search").is_some());
}

#[test]
fn narrowing_settings_with_focus_in_the_page_never_returns_to_hidden_search() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    search_for(settings, cx, "dark");
    // Past the field's clear button, into the page.
    keys(settings, cx, "tab tab");
    scx.simulate_resize(gpui::size(crate::ui::to_screen(480.), gpui::px(620.)));
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-search").is_none());
    keys(settings, cx, "escape");
    assert!(scx.debug_bounds("settings-search").is_some());
    assert!(scx.debug_bounds("settings-result-dark-emails").is_none());
}

#[test]
fn narrowing_settings_keeps_the_active_search_visible() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "tab");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let field = scx.debug_bounds("settings-search").unwrap();
    // Click the padding beside the icon, outside the text itself.
    scx.simulate_click(
        gpui::point(field.left() + gpui::px(8.), field.center().y),
        gpui::Modifiers::none(),
    );
    scx.simulate_input("da");
    scx.simulate_resize(gpui::size(crate::ui::to_screen(480.), gpui::px(620.)));
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-search").is_some());
    scx.simulate_input("rk");
    keys(settings, cx, "enter");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("settings-search").is_none());
    assert!(scx.debug_bounds("dark-emails").is_some());
    keys(settings, cx, "escape");
    assert!(scx.debug_bounds("settings-search").is_some());
}

#[test]
fn every_section_opens_in_turn() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut seen = vec![section(settings, cx)];
    // The next page's key on each system (`settings_keys.rs`).
    let next = if cfg!(target_os = "macos") {
        "cmd-]"
    } else {
        "ctrl-tab"
    };
    for _ in 1..Tab::DRAWN.len() {
        keys(settings, cx, next);
        seen.push(section(settings, cx));
    }
    // In the order they are drawn: Spaces after Accounts.
    let drawn: Vec<SharedString> = Tab::DRAWN.iter().map(|tab| tab.label()).collect();
    assert_eq!(seen, drawn);
    // Every section drawn once, and ⌘1 to ⌘9 keep the sections they had (Spaces is 11th).
    let mut sorted_drawn: Vec<_> = Tab::DRAWN.iter().map(|tab| tab.label()).collect();
    let mut sorted_all: Vec<_> = Tab::ALL.iter().map(|tab| tab.label()).collect();
    sorted_drawn.sort();
    sorted_all.sort();
    assert_eq!(sorted_drawn, sorted_all);
    assert_eq!(Tab::ALL.iter().position(|t| *t == Tab::Spaces), Some(10));
}

#[test]
fn registered_appearance_switches_keep_their_actions() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-3");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let (dark, conversations, preview) = nimbra.read_with(cx, |n, _| {
        (
            n.settings.dark_emails,
            n.settings.conversations,
            n.look.two_line_preview,
        )
    });
    for (density, own_line, visible) in [
        (Density::Compact, true, false),
        (Density::Default, false, false),
        (Density::Default, true, true),
    ] {
        nimbra.update(cx, |n, cx| {
            n.look.density = density;
            n.settings.subject_own_line = own_line;
            cx.notify();
        });
        settle(&mut scx, 2);
        assert_eq!(scx.debug_bounds("two-line-preview").is_some(), visible);
    }
    for id in ["dark-emails", "two-line-preview", "conversations"] {
        assert!(scx.debug_bounds(id).is_some(), "{id}");
        press(settings, cx, id, "space");
    }
    let stored = saved();
    assert_eq!(stored.dark_emails, !dark);
    assert_eq!(stored.conversations, !conversations);
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.look.two_line_preview),
        !preview
    );
}

#[test]
fn sound_row_stays_visible_but_inert_with_notifications_off() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-6");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    let sound = nimbra.read_with(cx, |n, _| n.settings.notify_sound);
    for enabled in [true, false] {
        nimbra.update(cx, |n, cx| {
            n.settings.notifications = enabled;
            cx.notify();
        });
        settle(&mut scx, 2);
        assert!(scx.debug_bounds("sound").is_some());
        press(settings, cx, "sound", "space");
        assert_eq!(nimbra.read_with(cx, |n, _| n.settings.notify_sound), !sound);
    }
}

#[test]
fn a_choice_moved_with_the_arrow_keys_is_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let every = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.check_every);
    assert_eq!(every(cx), 30);
    let settings = open_settings(&nimbra, cx);
    // General › Check for new mail every: from 30 seconds to the next option, a minute.
    press(settings, cx, "every", "right");
    assert_eq!((every(cx), saved().check_every), (60, 60));
}

#[test]
fn with_the_attachment_reminder_off_a_message_that_mentions_one_is_sent() {
    let work = server_with("me@work.example", "w1");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, std::slice::from_ref(&work));
    let settings = open_settings(&nimbra, cx);
    // Composing › Remind me of attachments: off, with Space.
    keys(settings, cx, "secondary-5");
    assert_eq!(section(settings, cx), Tab::Composing.label());
    press(settings, cx, "attachment-reminder", "space");
    let on = nimbra.read_with(cx, |nimbra, _| nimbra.settings.attachment_reminder);
    assert_eq!((on, saved().attachment_reminder), (false, false));
    // Back in the app's window, a message that says it has a file, without one.
    cx.update(|window, _| window.activate_window());
    write_new(cx, "mira@example.com", "Lunch", "The menu is attached");
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(
        sent(&work),
        [(
            "mira@example.com".to_string(),
            "Lunch".to_string(),
            "The menu is attached".to_string()
        )]
    );
}

/// What Settings › General › Backup says under its buttons.
fn backup_note(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> Option<String> {
    settings
        .read_with(cx, |settings, _| {
            settings.backup_note.as_ref().map(|n| n.to_string())
        })
        .expect("the Settings window is open")
}

#[test]
fn a_backup_exported_and_imported_brings_the_settings_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let every = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.settings.check_every);
    let settings = open_settings(&nimbra, cx);
    let file = crate::folders::data()
        .expect("the tests' folder")
        .join(nimbra_core::backup::FILE_NAME);
    // Export…, saved where the Save dialog says.
    press(settings, cx, "backup-export", "space");
    let saved_to = file.clone();
    cx.simulate_new_path_selection(move |_| Some(saved_to));
    cx.run_until_parked();
    assert!(file.exists());
    assert_eq!(
        backup_note(settings, cx),
        Some(
            t!(
                "settings-backup-saved",
                name = nimbra_core::backup::FILE_NAME
            )
            .to_string()
        )
    );
    // Settings changed since, the tray's among them (#890).
    press(settings, cx, "every", "right");
    assert_eq!(every(cx), 60);
    crate::tray::set_kept_in_tray(false);
    // Import…, the file picked in the Open dialog, and Return in "Replace your settings?".
    press(settings, cx, "backup-import", "space");
    let picked = file.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    let asked = settings
        .read_with(cx, |settings, _| settings.confirm_import.is_some())
        .expect("the Settings window is open");
    assert!(asked, "the import asks first");
    keys(settings, cx, "enter");
    assert_eq!((every(cx), saved().check_every), (30, 30));
    assert!(crate::tray::kept_in_tray(), "the tray's setting comes back");
    assert!(
        backup_note(settings, cx).is_some(),
        "it says what was imported"
    );
}

#[test]
fn a_key_typed_for_a_shortcut_works_in_the_app() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // Shortcuts › Mark done: its keys pressed, then Y typed, which waits a moment for a
    // second key (G then I is one key) before it is taken.
    keys(settings, cx, "secondary-9");
    assert_eq!(section(settings, cx), Tab::Shortcuts.label());
    press(settings, cx, "sc-keys-mark-done", "space");
    keys(settings, cx, "y");
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(
        crate::shortcuts::current().get("mark-done").cloned(),
        Some(vec!["y".to_string()])
    );
    // In the app's window, Y marks the open thread done, and E no longer does.
    cx.update(|window, _| window.activate_window());
    crate::app::app_tests::open_the_top(cx);
    let rows = |cx: &mut VisualTestContext| nimbra.read_with(cx, |n, _| n.visible().len());
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(rows(cx), 1);
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(rows(cx), 0);
}

#[test]
fn leaving_settings_while_a_key_is_being_typed_gives_the_app_its_keys_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    // In front, as it is once opened.
    cx.cx
        .update_window(settings.into(), |_, window, _| window.activate_window())
        .expect("the Settings window is open");
    cx.run_until_parked();
    // Shortcuts › Mark done: its keys pressed, waiting for a key to be typed.
    keys(settings, cx, "secondary-9");
    press(settings, cx, "sc-keys-mark-done", "space");
    let typing = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |settings, _| settings.record.is_some())
            .expect("the Settings window is open")
    };
    assert!(typing(cx));
    // The app's window clicked instead: no key is typed, and E marks the open thread done.
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert!(
        !typing(cx),
        "typing a key ended as Settings went to the back"
    );
    crate::app::app_tests::open_the_top(cx);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(nimbra.read_with(cx, |n, _| n.visible().len()), 0);
}

/// Composing, with a new signature for the account holding `html`.
fn a_signature(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    html: &str,
) -> String {
    keys(settings, cx, "secondary-5");
    let html = html.to_string();
    settings
        .update(cx, |settings, _, cx| {
            settings.new_signature(cx);
            let id = settings.sig_editing(cx).expect("a signature").id;
            settings.change_signature(&id, cx, |s| s.html = html);
            id
        })
        .expect("the Settings window is open")
}

/// Signature `id` as saved.
fn signature_html(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str) -> String {
    nimbra.read_with(cx, |n, _| {
        n.settings
            .signature(id)
            .expect("the signature")
            .html
            .clone()
    })
}

#[test]
fn a_signature_from_writing_help_takes_the_old_ones_place_and_undo_brings_it_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let old = "<div><b>Mira</b></div>";
    let id = a_signature(settings, cx, old);
    // What the model wrote, as `prompt::signature_html` leaves it: a table, which the Text
    // editor can't hold, so it shows in the Preview.
    let made = "<table><tbody><tr><td>Mira Kovač</td><td>riangle.com</td></tr></tbody></table>";
    settings
        .update(cx, |settings, _, cx| {
            let signature = settings.sig_editing(cx).expect("a signature");
            settings.open_sig_ai(signature, cx);
            settings.sig_ai_apply(&id, made.to_string(), "two columns".to_string(), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert_eq!(signature_html(&nimbra, cx, &id), made);
    let (open, mode, undo) = settings
        .read_with(cx, |s, _| {
            (s.sig_ai.is_some(), s.sig_mode, s.sig_ai_can_undo(&id))
        })
        .expect("the Settings window is open");
    assert_eq!((open, mode, undo), (false, SigMode::Preview, true));
    // Undo, from the keyboard: the one before, back in the Text editor.
    press(settings, cx, "sig-ai-undo", "space");
    assert_eq!(signature_html(&nimbra, cx, &id), old);
    let (mode, undo) = settings
        .read_with(cx, |s, _| (s.sig_mode, s.sig_ai_can_undo(&id)))
        .expect("the Settings window is open");
    assert_eq!((mode, undo), (SigMode::Text, false));
}

#[test]
fn a_signature_edited_by_hand_after_writing_help_keeps_the_edit() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let id = a_signature(settings, cx, "<div>Mira</div>");
    settings
        .update(cx, |settings, _, cx| {
            settings.sig_ai_apply(
                &id,
                "<div>Mira Kovač</div>".to_string(),
                "full name".to_string(),
                cx,
            );
            // Then changed in the HTML editor: Undo would lose that, so it goes.
            settings.sig_ai_edited(&id);
        })
        .expect("the Settings window is open");
    let undo = settings
        .read_with(cx, |s, _| s.sig_ai_can_undo(&id))
        .expect("the Settings window is open");
    assert!(!undo);
}

#[test]
fn escape_closes_writing_help_and_stops_what_it_asked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    a_signature(settings, cx, "<div>Mira</div>");
    let cancel = crate::ai::model::Cancel::new();
    let asked = cancel.clone();
    settings
        .update(cx, move |settings, _, cx| {
            let signature = settings.sig_editing(cx).expect("a signature");
            settings.open_sig_ai(signature, cx);
            // As if asked: the request on its way.
            if let Some(chat) = &mut settings.sig_ai {
                chat.state =
                    settings_signature_ai::SigAiState::Running(crate::ai::StopOnDrop(asked));
            }
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "escape");
    let open = settings
        .read_with(cx, |s, _| s.sig_ai.is_some())
        .expect("the Settings window is open");
    assert!(!open, "Escape closes the chat, not the window");
    assert!(cancel.is_cancelled());
    assert!(nimbra.read_with(cx, |n, _| n.settings_window.is_some()));
}

#[test]
fn return_with_nothing_asked_asks_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    a_signature(settings, cx, "<div>Mira</div>");
    settings
        .update(cx, |settings, _, cx| {
            let signature = settings.sig_editing(cx).expect("a signature");
            settings.open_sig_ai(signature, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "space space enter");
    let asking = settings
        .read_with(cx, |s, _| {
            s.sig_ai
                .as_ref()
                .is_some_and(|chat| matches!(chat.state, settings_signature_ai::SigAiState::Asking))
        })
        .expect("the Settings window is open");
    assert!(asking);
}

#[test]
fn a_signature_asked_for_streams_in_cleaned_and_takes_the_old_ones_place() {
    // The model's answer, with what no signature keeps: a script and an onclick.
    let answer = "Here it is:\n```html\n<table role=\"presentation\"><tr><td><b>Mira Kovač</b><script>alert(1)</script></td><td><a href=\"https://riangle.com\" onclick=\"steal()\">riangle.com</a></td></tr></table>\n```";
    let server = crate::ai::loopback::Loopback::start(move |_| {
        crate::ai::loopback::Answer::Stream(
            answer.split_inclusive(' ').map(str::to_string).collect(),
        )
    });
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let _ai = crate::ai::loopback::LocalAi::on(&server);
    let settings = open_settings(&nimbra, cx);
    let old = "<div><b>Mira</b></div>";
    let id = a_signature(settings, cx, old);
    // The toolbar's sparkles, from the keyboard, then what the user wants and Return.
    press(settings, cx, "sig-ai-open", "space");
    keys(settings, cx, "t w o space c o l u m n s enter");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while signature_html(&nimbra, cx, &id) == old {
        assert!(
            std::time::Instant::now() < deadline,
            "the signature never came"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.run_until_parked();
    }
    let html = signature_html(&nimbra, cx, &id);
    assert!(
        html.contains("Mira Kovač") && html.contains("https://riangle.com"),
        "{html}"
    );
    assert!(
        !html.contains("script") && !html.contains("onclick") && !html.contains("```"),
        "{html}"
    );
    let asked = &server.asked()[0].body;
    assert!(
        asked.contains("two columns") && asked.contains("<b>Mira</b>"),
        "{asked}"
    );
    // The chat closed on the new signature, and remembers the ask for the next one.
    let (open, undo) = settings
        .read_with(cx, |s, _| (s.sig_ai.is_some(), s.sig_ai_can_undo(&id)))
        .expect("the Settings window is open");
    assert_eq!((open, undo), (false, true));
}

/// Settings › Accounts on the page of the account shown, drawn.
fn account_page(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> WindowHandle<SettingsWindow> {
    let id = nimbra.read_with(cx, |n, _| n.account_id.clone());
    nimbra.update(cx, |n, cx| n.open_account_page(id, cx));
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens");
    settings
        .update(cx, |_, _, cx| cx.notify())
        .expect("the Settings window is open");
    cx.run_until_parked();
    settings
}

/// `address` typed in Shared mailboxes, and Return.
fn add_shared(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext, address: &str) {
    let address = address.to_string();
    settings
        .update(cx, |settings, window, cx| {
            settings
                .shared_address
                .update(cx, |input, cx| input.set(address, usize::MAX, cx));
            let focus = settings.shared_address.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "enter");
}

/// The shared mailboxes of the account shown, in the app and as saved.
fn shared(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
    let id = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let addresses = |account: Option<&crate::settings::AccountRef>| -> Vec<String> {
        account
            .map(|a| {
                a.shared_mailboxes
                    .iter()
                    .map(|m| m.address.clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    let shown = nimbra.read_with(cx, |n, _| {
        addresses(n.settings.accounts.iter().find(|a| a.id == id))
    });
    let saved = saved();
    (shown, addresses(saved.accounts.iter().find(|a| a.id == id)))
}

/// Why the last shared mailbox typed was not added, as the page says.
fn shared_error(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> Option<String> {
    settings
        .read_with(cx, |s, _| s.shared_error.as_ref().map(|e| e.to_string()))
        .expect("the Settings window is open")
}

#[test]
fn only_a_microsoft_accounts_page_has_shared_mailboxes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let shown_for = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |s, _| s.shared_for.clone())
            .expect("the Settings window is open")
    };
    // An IMAP account's page has none.
    assert_eq!(shown_for(cx), None);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    settings
        .update(cx, |_, _, cx| cx.notify())
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert_eq!(shown_for(cx), Some(ids[0].clone()));
}

#[test]
fn a_shared_mailbox_is_checked_then_added_and_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    let settings = account_page(&nimbra, cx);
    // Refused before Microsoft is asked, in the page's words.
    for (address, why) in [
        ("support", t!("errors-shared-mailbox-not-an-address")),
        ("ME@work.example", t!("errors-shared-mailbox-own-address")),
    ] {
        add_shared(settings, cx, address);
        assert_eq!(
            shared_error(settings, cx),
            Some(why.to_string()),
            "{address}"
        );
        assert_eq!(shared(&nimbra, cx), (vec![], vec![]));
    }
    // Microsoft doesn't let the user in: said under the field, and nothing is added.
    add_shared(settings, cx, "noaccess@work.example");
    let why = shared_error(settings, cx).expect("why it was not added");
    assert!(
        why.contains("noaccess@work.example") && why.contains("Full Access"),
        "{why}"
    );
    assert_eq!(shared(&nimbra, cx), (vec![], vec![]));
    // Typing again clears it.
    add_shared(settings, cx, "support@work.example");
    assert_eq!(shared_error(settings, cx), None);
    let added = vec!["support@work.example".to_string()];
    assert_eq!(shared(&nimbra, cx), (added.clone(), added.clone()));
    let (busy, left) = settings
        .read_with(cx, |s, cx| {
            (
                s.shared_checking.clone(),
                s.shared_address.read(cx).text().to_string(),
            )
        })
        .expect("the Settings window is open");
    assert_eq!((busy, left.as_str()), (None, ""), "ready for another");
    // Twice: already there.
    add_shared(settings, cx, "Support@work.example");
    assert_eq!(
        shared_error(settings, cx),
        Some(t!("errors-shared-mailbox-already-there").to_string())
    );
    assert_eq!(shared(&nimbra, cx), (added.clone(), added));
}

#[test]
fn a_shared_mailbox_removed_is_saved_without_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    crate::app::app_tests::as_microsoft(&nimbra, cx);
    let settings = account_page(&nimbra, cx);
    add_shared(settings, cx, "support@work.example");
    add_shared(settings, cx, "billing@work.example");
    // The first one's Remove, from the keyboard.
    settings
        .update(cx, |settings, window, cx| {
            let focus = settings.stops.handle(("shared-remove", 0usize), cx);
            window.focus(&focus, cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    keys(settings, cx, "space");
    let up = gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("space").expect("a key"),
    };
    cx.cx
        .update_window(settings.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let left = vec!["billing@work.example".to_string()];
    assert_eq!(shared(&nimbra, cx), (left.clone(), left));
}

/// Assistants turned on, what they may do kept in memory (`mcp::access` in tests), for
/// one test at a time: the MCP tests share both. Turned off again however the test ends.
struct AssistantsOn(#[allow(dead_code)] tokio::sync::MutexGuard<'static, ()>);

impl AssistantsOn {
    fn with(access: crate::mcp::access::Access) -> Self {
        let serial = futures::executor::block_on(crate::mcp::tests_serial());
        crate::mcp::access::set_loaded(access);
        crate::mcp::access::TEST_ON.store(true, std::sync::atomic::Ordering::SeqCst);
        AssistantsOn(serial)
    }
}

impl Drop for AssistantsOn {
    fn drop(&mut self) {
        crate::mcp::access::TEST_ON.store(false, std::sync::atomic::Ordering::SeqCst);
        crate::mcp::access::set_loaded(Default::default());
    }
}

/// What assistants may do, as the MCP server reads it.
fn access_now() -> crate::mcp::access::Access {
    crate::mcp::access::loaded().expect("the record, set by the test")
}

#[test]
fn an_accounts_level_for_assistants_is_what_they_are_allowed() {
    use crate::mcp::access::Level;
    let _on = AssistantsOn::with(Default::default());
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let id = nimbra.read_with(cx, |n, _| n.settings.accounts[0].id.clone());
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-8");
    assert_eq!(section(settings, cx), Tab::Assistants.label());
    assert_eq!(access_now().level(&id), Level::Off);
    // The account's level: from Off to Read, then Triage.
    press(settings, cx, "mcp-level-0", "right");
    assert_eq!(access_now().level(&id), Level::Read);
    press(settings, cx, "mcp-level-0", "right");
    assert_eq!(access_now().level(&id), Level::Triage);
    // Back to Off: the account is gone from the record, not kept at Off.
    press(settings, cx, "mcp-level-0", "left");
    press(settings, cx, "mcp-level-0", "left");
    assert!(
        !access_now().levels.contains_key(&id),
        "{:?}",
        access_now().levels
    );
}

#[test]
fn files_for_assistants_are_none_a_folder_picked_or_any() {
    use crate::mcp::local::Files;
    let _on = AssistantsOn::with(Default::default());
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-8");
    assert_eq!(access_now().files, Files::Off);
    let folder = crate::folders::data().expect("the tests' folder");
    let file = folder.join("not-a-folder.txt");
    std::fs::write(&file, "x").expect("a file in the tests' folder");
    // A folder: the picker cancelled keeps none, a file picked is no folder.
    press(settings, cx, "mcp-files", "right");
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Off);
    press(settings, cx, "mcp-files", "right");
    cx.simulate_path_prompt_response(move |_| Some(vec![file]));
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Off);
    // The folder picked is the one assistants may attach from.
    press(settings, cx, "mcp-files", "right");
    let picked = folder.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Folder(folder.clone()));
    // Any file; back to a folder, the picker cancelled keeps any file; then none.
    press(settings, cx, "mcp-files", "right");
    assert_eq!(access_now().files, Files::Any);
    press(settings, cx, "mcp-files", "left");
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(access_now().files, Files::Any);
    press(settings, cx, "mcp-files", "left");
    let picked = folder.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    press(settings, cx, "mcp-files", "left");
    assert_eq!(access_now().files, Files::Off);
}

#[test]
fn an_assistant_answered_for_is_forgotten_from_the_keyboard() {
    let mut access = crate::mcp::access::Access::default();
    access.clients.push(crate::mcp::access::Client {
        name: "Claude".into(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    let _on = AssistantsOn::with(access);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    keys(settings, cx, "secondary-8");
    // Its Forget, with Space: asked again the next time it connects.
    press(settings, cx, ("mcp-forget", 0usize), "space");
    assert!(
        access_now().clients.is_empty(),
        "{:?}",
        access_now().clients
    );
}

/// Settings › Spaces open on the app launched in Spaces (`spaces_tests`): Home (`h1`) then
/// Work (`w1`, `w2`). The Settings window's own test context, for the pointer.
fn spaces_page(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> (WindowHandle<SettingsWindow>, VisualTestContext) {
    let settings = open_settings(nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Spaces;
            cx.notify();
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    (settings, scx)
}

/// `n` frames of the Settings window, a little apart.
fn settle(scx: &mut VisualTestContext, n: usize) {
    for _ in 0..n {
        std::thread::sleep(std::time::Duration::from_millis(4));
        scx.update(|window, cx| window.simulate_next_frame(cx));
        scx.run_until_parked();
    }
}

fn bounds_of(scx: &mut VisualTestContext, what: String) -> gpui::Bounds<gpui::Pixels> {
    let what: &'static str = Box::leak(what.into_boxed_str());
    scx.debug_bounds(what)
        .unwrap_or_else(|| panic!("{what} drawn"))
}

#[test]
fn an_account_dragged_to_another_space_opens_its_place_there_and_settles_into_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work's first account, onto Home's card.
    let row = bounds_of(&mut scx, "space-account-1-0".into());
    let target = bounds_of(&mut scx, "space-card-0".into());
    let work_card = bounds_of(&mut scx, "space-card-1".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(
        scx.update(|_, cx| cx.has_active_drag()),
        "the account drags"
    );
    let key = crate::glide::key_of(&ids[0]);
    assert!(crate::glide::flying(key));
    // Its card stands in for it at its own size, picked up where it was.
    let from = crate::glide::picked_from().expect("a drag");
    // (with the line above it, which it takes along)
    assert_eq!(from, row.origin - point(px(0.), px(1.)));
    let over = point(target.center().x, target.bottom() - px(4.));
    scx.simulate_mouse_move(over, MouseButton::Left, none);
    settle(&mut scx, 2);
    // Past the slot's opening (animations run on the test's clock).
    scx.executor()
        .advance_clock(std::time::Duration::from_millis(250));
    settle(&mut scx, 2);
    let dropping = settings
        .read_with(&scx, |s, _| s.space_drop.clone())
        .expect("open");
    assert_eq!(dropping, Some((home.clone(), ids[0].clone())));
    // Home's card grew a place as tall as the row, and the row's own place closed.
    let grown = bounds_of(&mut scx, "space-card-0".into());
    let tall = f32::from(grown.size.height - target.size.height);
    // (with the line between rows the account brings)
    assert!(
        (tall - f32::from(row.size.height) - 1.).abs() < 0.5,
        "{tall} {row:?}"
    );
    let work = nimbra.read_with(cx, |n, _| n.settings.space_of(&ids[0]).to_string());
    assert_eq!(
        super::settings_spaces::part_height(&work, &format!("row/{}", ids[0])),
        Some(0.),
        "its place closes"
    );
    let source = bounds_of(&mut scx, "space-card-1".into());
    let shrunk = f32::from(work_card.size.height - source.size.height);
    // (its line going with it)
    assert!(
        (shrunk - f32::from(row.size.height) - 1.).abs() < 0.5,
        "{shrunk} {source:?}"
    );
    // Dropped: it settles into that place (not where it was let go), in Home.
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    scx.run_until_parked();
    let landing = crate::glide::ghost_targets();
    let (to, landed) = *landing.last().expect("its card settles");
    assert!(landed);
    assert_ne!(to, from);
    assert!(grown.contains(&to), "{to:?} in {grown:?}");
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[0]), home));
    settle(&mut scx, 80);
    assert!(!crate::glide::flying(key));
}

#[test]
fn esc_lets_go_of_a_dragged_account_and_it_flies_back() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, _home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    let row = bounds_of(&mut scx, "space-account-1-1".into());
    let target = bounds_of(&mut scx, "space-card-0".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    scx.simulate_mouse_move(target.center(), MouseButton::Left, none);
    settle(&mut scx, 4);
    let from = crate::glide::picked_from().expect("a drag");
    scx.simulate_keystrokes("escape");
    scx.run_until_parked();
    assert!(!scx.update(|_, cx| cx.has_active_drag()), "let go");
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(!landed);
    assert_eq!(to, from, "back where it was");
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[1]), work));
    // The button coming up later drops nothing.
    scx.simulate_mouse_up(target.center(), MouseButton::Left, none);
    settle(&mut scx, 80);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[1]), work));
}

#[test]
fn a_space_card_lifts_whole_and_lands_in_the_place_it_opened() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, _home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    let (first, second) = (
        bounds_of(&mut scx, "space-card-0".into()),
        bounds_of(&mut scx, "space-card-1".into()),
    );
    // Picked up by its header, Work's card lifts whole: its size, picked up where it was.
    let grab = point(second.center().x, second.top() + px(20.));
    scx.simulate_mouse_down(grab, MouseButton::Left, none);
    scx.simulate_mouse_move(grab + point(px(0.), px(6.)), MouseButton::Left, none);
    assert!(scx.update(|_, cx| cx.has_active_drag()), "the card drags");
    let key = crate::glide::key_of(&work);
    let size = crate::glide::size_of(super::settings_spaces::CARDS, key).expect("measured");
    assert_eq!(size, second.size);
    assert_eq!(crate::glide::picked_from(), Some(second.origin));
    // Over Home's: Home slides down by Work's place, and Work lands where Home was.
    let over = point(first.center().x, first.top() + px(10.));
    scx.simulate_mouse_move(over, MouseButton::Left, none);
    settle(&mut scx, 60);
    let slid = bounds_of(&mut scx, "space-card-0".into());
    let _ = slid;
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    scx.run_until_parked();
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(landed);
    assert_eq!(to, first.origin);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.spaces[0].id, work));
}

/// One frame of the Settings window `ms` later on the test's clock (the cards' heights ease
/// on it).
fn frame(scx: &mut VisualTestContext, ms: u64) {
    scx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    scx.update(|window, cx| window.simulate_next_frame(cx));
    scx.run_until_parked();
}

fn height(b: gpui::Bounds<gpui::Pixels>) -> f32 {
    f32::from(b.size.height)
}

/// Spaces Work (`w1`, `w2`), Empty (no accounts) and Home (`h1`), in that order, on
/// Settings › Spaces: the empty Space's id.
fn with_an_empty_space(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, home: &str) -> String {
    let empty = nimbra.update(cx, |n, cx| {
        let id = n.settings.add_space("Home", "Empty", None, None);
        n.settings.move_space(home, 2);
        cx.notify();
        id
    });
    cx.run_until_parked();
    empty
}

#[test]
fn an_account_reorders_within_its_space_and_leaves_the_others_in_place() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    // Home's account between Work's two, among them all.
    nimbra.update(cx, |n, _| {
        n.settings.move_account(&ids[2], 1);
    });
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work's second account dragged onto its first: the first slides down to open the gap.
    let (first, second) = (
        bounds_of(&mut scx, "space-account-1-0".into()),
        bounds_of(&mut scx, "space-account-1-1".into()),
    );
    scx.simulate_mouse_down(second.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        second.center() - point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    assert!(
        scx.update(|_, cx| cx.has_active_drag()),
        "the account drags"
    );
    let over = point(first.center().x, first.top() + px(6.));
    scx.simulate_mouse_move(over, MouseButton::Left, none);
    settle(&mut scx, 60);
    let slid = bounds_of(&mut scx, "space-account-1-0".into());
    assert!(
        (f32::from(slid.top() - first.top()) - f32::from(second.top() - first.top())).abs() < 0.5,
        "the first slid down by a place: {slid:?} {first:?}"
    );
    scx.simulate_mouse_up(over, MouseButton::Left, none);
    scx.run_until_parked();
    // It lands in the gap, where the first was.
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(landed);
    assert_eq!(to, first.origin - point(px(0.), px(1.)));
    settle(&mut scx, 80);
    let order = |n: &Nimbra, space: &str| -> Vec<String> {
        n.settings
            .accounts_in_space(space)
            .map(|a| a.id.clone())
            .collect()
    };
    nimbra.read_with(cx, |n, _| {
        assert_eq!(order(n, &work), [ids[1].clone(), ids[0].clone()]);
        assert_eq!(order(n, &home), [ids[2].clone()]);
        // Work is shown: the sidebar's and All inboxes' order is the new one.
        let shown: Vec<String> = n.settings.space_accounts().map(|a| a.id.clone()).collect();
        assert_eq!(shown, [ids[1].clone(), ids[0].clone()]);
        // Home's account is still after Work's first one.
        let at = |id: &str| n.settings.accounts.iter().position(|a| a.id == id);
        assert!(at(&ids[1]) < at(&ids[2]), "{:?}", n.settings.accounts);
    });
    crate::settings::flush();
    let saved: Vec<String> = crate::settings::load()
        .accounts
        .iter()
        .map(|a| a.id.clone())
        .collect();
    let kept: Vec<String> = nimbra.read_with(cx, |n, _| {
        n.settings.accounts.iter().map(|a| a.id.clone()).collect()
    });
    assert_eq!(saved, kept, "kept");
}

#[test]
fn dropped_on_its_own_place_an_account_keeps_its_order() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, _home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    let row = bounds_of(&mut scx, "space-account-1-0".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    settle(&mut scx, 10);
    scx.simulate_mouse_up(row.center(), MouseButton::Left, none);
    scx.run_until_parked();
    settle(&mut scx, 80);
    nimbra.read_with(cx, |n, _| {
        let order: Vec<&str> = n
            .settings
            .accounts_in_space(&work)
            .map(|a| a.id.as_str())
            .collect();
        assert_eq!(order, [ids[0].as_str(), ids[1].as_str()]);
    });
}

/// Drags `row` onto the middle of the card `card`, a frame at a time: the heights of the
/// cards `watch` at each frame (`ms` apart, `frames` of them).
fn heights_while(
    scx: &mut VisualTestContext,
    watch: &[&str],
    frames: usize,
    ms: u64,
) -> Vec<Vec<gpui::Bounds<gpui::Pixels>>> {
    (0..frames)
        .map(|_| {
            frame(scx, ms);
            watch
                .iter()
                .map(|w| bounds_of(scx, (*w).to_string()))
                .collect()
        })
        .collect()
}

fn monotonic(values: &[f32], up: bool) -> bool {
    values.windows(2).all(|w| {
        if up {
            w[1] >= w[0] - 0.01
        } else {
            w[1] <= w[0] + 0.01
        }
    })
}

#[test]
fn an_empty_space_turns_its_line_into_the_slot_in_one_height_and_the_drop_settles_in_it() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, _work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let empty = with_an_empty_space(&nimbra, cx, &home);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work, Empty, Home: Home's only account into Empty, above it.
    let (target, next, row) = (
        bounds_of(&mut scx, "space-card-1".into()),
        bounds_of(&mut scx, "space-card-2".into()),
        bounds_of(&mut scx, "space-account-2-0".into()),
    );
    let line = bounds_of(&mut scx, "space-place-1".into());
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() - point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    scx.simulate_mouse_move(target.center(), MouseButton::Left, none);
    let seen = heights_while(&mut scx, &["space-card-1", "space-card-2"], 16, 16);
    let grown: Vec<f32> = seen.iter().map(|b| height(b[0])).collect();
    // The empty card grows in one go, never past its end: its line's place becomes the
    // row's (no line and slot one under the other).
    let growth = f32::from(row.size.height) + 1. - height(line);
    assert!(monotonic(&grown, true), "{grown:?}");
    let end = *grown.last().expect("frames");
    assert!(
        (end - height(target) - growth).abs() < 0.5,
        "{end} {target:?} {growth}"
    );
    assert!(
        grown.windows(2).all(|w| w[1] - w[0] < growth * 0.5),
        "no jump: {grown:?}"
    );
    // The card under it moves by what it grew and no more (its own account's place,
    // below, closes after it: it doesn't take the card up).
    for b in &seen {
        let moved = f32::from(b[1].top() - next.top());
        let grew = height(b[0]) - height(target);
        assert!((moved - grew).abs() < 0.5, "{moved} {grew}");
        // Never over it.
        assert!(b[1].top() >= b[0].bottom(), "{b:?}");
    }
    // The card it left turned into the empty state: shorter by its row, taller by the line.
    let source: Vec<f32> = seen.iter().map(|b| height(b[1])).collect();
    assert!(monotonic(&source, false), "{source:?}");
    assert!(
        (height(next) - source.last().copied().unwrap_or_default() - growth).abs() < 0.5,
        "{next:?} {source:?}"
    );
    let place = bounds_of(&mut scx, "space-place-1".into());
    assert!((height(place) - f32::from(row.size.height) - 1.).abs() < 0.5);
    // Dropped: its card settles into the slot, and the card keeps its height throughout.
    let before = bounds_of(&mut scx, "space-card-1".into());
    scx.simulate_mouse_up(target.center(), MouseButton::Left, none);
    scx.run_until_parked();
    let (to, landed) = *crate::glide::ghost_targets().last().expect("its card");
    assert!(landed);
    assert!(place.contains(&to), "{to:?} in {place:?}");
    assert_eq!(to.y, place.top());
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[2]), empty));
    for _ in 0..40 {
        frame(&mut scx, 16);
        let now = bounds_of(&mut scx, "space-card-1".into());
        assert!(
            (height(now) - height(before)).abs() < 0.5,
            "{now:?} {before:?}"
        );
    }
    // The line and slot are gone: the card is its header and the account.
    assert!(scx.debug_bounds("space-place-1").is_none(), "no place left");
    let landed = bounds_of(&mut scx, "space-account-1-0".into());
    assert_eq!(landed.origin, to + point(px(0.), px(1.)));
    // Home is the empty one now: its line, at the line's height.
    let home_place = bounds_of(&mut scx, "space-place-2".into());
    assert!((height(home_place) - height(line)).abs() < 0.5);
}

#[test]
fn off_the_empty_space_the_slot_turns_back_into_its_line() {
    use gpui::{Modifiers, MouseButton, point, px};
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let _empty = with_an_empty_space(&nimbra, cx, &home);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    let none = Modifiers::none();
    // Work's first account over Empty (below it), halfway, then off every card.
    let (target, row) = (
        bounds_of(&mut scx, "space-card-1".into()),
        bounds_of(&mut scx, "space-account-0-0".into()),
    );
    scx.simulate_mouse_down(row.center(), MouseButton::Left, none);
    scx.simulate_mouse_move(
        row.center() + point(px(0.), px(6.)),
        MouseButton::Left,
        none,
    );
    scx.simulate_mouse_move(target.center(), MouseButton::Left, none);
    let opening = heights_while(&mut scx, &["space-card-1"], 6, 16);
    let half = height(opening.last().expect("frames")[0]);
    assert!(half > height(target) + 0.5, "it began to open: {half}");
    let away = point(target.left() - px(200.), target.center().y);
    scx.simulate_mouse_move(away, MouseButton::Left, none);
    let closing = heights_while(&mut scx, &["space-card-1"], 20, 16);
    let heights: Vec<f32> = closing.iter().map(|b| height(b[0])).collect();
    // From where it was, back down, with no jump up first.
    assert!(heights[0] <= half + 0.01, "{half} {heights:?}");
    assert!(monotonic(&heights, false), "{heights:?}");
    let end = *heights.last().expect("frames");
    assert!((end - height(target)).abs() < 0.5, "{end} {target:?}");
    // Its line is there again, whole.
    assert_eq!(
        super::settings_spaces::part_height(&_empty, "empty"),
        Some(1.)
    );
    scx.simulate_mouse_up(away, MouseButton::Left, none);
    settle(&mut scx, 80);
    nimbra.read_with(cx, |n, _| assert_eq!(n.settings.space_of(&ids[0]), work));
}

/// Settings › Spaces with no Spaces (two accounts), `width` wide.
fn no_spaces_page(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Entity<Nimbra>,
    WindowHandle<SettingsWindow>,
    VisualTestContext,
) {
    let servers = [
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    ];
    let (one, _, nimbra, cx) = launched_with(app, &servers);
    let (settings, scx) = spaces_page(&nimbra, cx);
    (one, nimbra, settings, scx)
}

#[test]
fn spaces_page_without_spaces_draws_the_illustration_points_button_and_switch() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, settings, mut scx) = no_spaces_page(&mut app);
    settle(&mut scx, 2);
    for what in [
        "spaces-illustration",
        "spaces-points",
        "spaces-actions",
        "settings-space-new",
        "spaces-switcher-setting",
    ] {
        assert!(scx.debug_bounds(what).is_some(), "{what}");
    }
    assert!(scx.debug_bounds("spaces-intro-switcher").is_none());
    // Top to bottom: illustration, points, New Space, the setting.
    let order = [
        "spaces-illustration",
        "spaces-points",
        "spaces-actions",
        "spaces-switcher-setting",
    ]
    .map(|w| bounds_of(&mut scx, w.into()));
    for pair in order.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top(), "{pair:?}");
    }
    // The switch flips the setting, and the main window's band follows.
    press(settings, &mut scx, "space-switcher-shown", "space");
    nimbra.read_with(&scx, |n, _| {
        assert!(!n.sidebar_prefs.show_space_switcher && !n.band_shown())
    });
    press(settings, &mut scx, "space-switcher-shown", "space");
    nimbra.read_with(&scx, |n, _| assert!(n.band_shown()));
}

#[test]
fn spaces_page_with_spaces_has_the_compact_intro_and_the_switch() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    let (_settings, mut scx) = spaces_page(&nimbra, cx);
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("spaces-intro-switcher").is_some());
    assert!(scx.debug_bounds("spaces-illustration").is_none());
    assert!(scx.debug_bounds("spaces-points").is_none());
    assert!(scx.debug_bounds("space-card-0").is_some());
    let card = bounds_of(&mut scx, "space-card-1".into());
    let setting = bounds_of(&mut scx, "spaces-switcher-setting".into());
    assert!(card.bottom() <= setting.top());
    // A click on Home's item in the capsule switches to it.
    let capsule = bounds_of(&mut scx, "spaces-intro-switcher".into());
    let _ = work;
    scx.simulate_click(
        gpui::point(capsule.left() + gpui::px(18.), capsule.center().y),
        gpui::Modifiers::none(),
    );
    scx.run_until_parked();
    nimbra.read_with(&scx, |n, _| assert_eq!(n.settings.active_space_id(), home));
}

#[test]
fn spaces_page_without_spaces_fits_down_to_the_narrowest_window() {
    use gpui::px;
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, _settings, mut scx) = no_spaces_page(&mut app);
    for width in [860., 640., 560., 480., 420.] {
        scx.simulate_resize(gpui::size(crate::ui::to_screen(width), px(900.)));
        settle(&mut scx, 2);
        let window = crate::ui::to_screen(width);
        let stage = bounds_of(&mut scx, "spaces-illustration".into());
        let points = bounds_of(&mut scx, "spaces-points".into());
        let actions = bounds_of(&mut scx, "spaces-actions".into());
        let setting = bounds_of(&mut scx, "spaces-switcher-setting".into());
        for (what, b) in [
            ("stage", stage),
            ("points", points),
            ("actions", actions),
            ("setting", setting),
        ] {
            assert!(
                b.right() <= window + px(0.5) && b.left() >= px(-0.5),
                "{width}: {what} {b:?}"
            );
            assert!(
                b.right() <= stage.right() + px(0.5),
                "{width}: {what} {b:?} past {stage:?}"
            );
        }
        let content = crate::ui::from_screen(stage.size.width);
        let layout = super::settings_spaces_intro::IntroLayout::at(content);
        // Narrow, the points stack: taller than one column of three.
        let tall = crate::ui::from_screen(points.size.height);
        if layout.wide {
            assert!(tall < 140., "{width}: {tall}");
        } else {
            assert!(tall > 120., "{width}: {tall}");
        }
    }
}

#[test]
fn privacy_and_security_keeps_its_rows_while_the_window_comes_forward() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@example.com", "t1")]);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |settings, _, cx| settings.show(Tab::Privacy, None, cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    let shown = |cx: &mut VisualTestContext| {
        settings
            .read_with(cx, |settings, _| {
                (settings.blocked.is_some(), settings.usage.is_some())
            })
            .expect("the Settings window is open")
    };
    assert_eq!(
        shown(cx),
        (true, true),
        "the blocked senders and the mail measured"
    );
    // The pointer passing over the window brings it forward on Linux.
    settings
        .update(cx, |settings, _, cx| settings.came_forward(cx))
        .expect("the Settings window is open");
    assert_eq!(
        shown(cx),
        (true, true),
        "nothing blinks out while read again"
    );
    cx.run_until_parked();
    assert_eq!(shown(cx), (true, true));
}

#[test]
fn a_mailbox_picked_on_the_account_page_is_saved() {
    use nimbra_core::mail::Role;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let _settings = account_page(&nimbra, cx);
    let id = ids[0].clone();
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Archive, Some("f4f6c64".into()), cx);
        // One folder does one job.
        n.set_mailbox(&id, Role::Trash, Some("f4f6c64".into()), cx);
    });
    cx.run_until_parked();
    let saved = saved();
    let chosen = &saved
        .accounts
        .iter()
        .find(|a| a.id == id)
        .unwrap()
        .mailboxes;
    assert_eq!(
        (chosen.get(Role::Archive), chosen.get(Role::Trash)),
        (None, Some("f4f6c64"))
    );
}

/// The folder chosen for `role` by `account`, as saved on disk.
fn saved_mailbox(account: &str, role: nimbra_core::mail::Role) -> Option<String> {
    saved()
        .accounts
        .iter()
        .find(|a| a.id == account)
        .and_then(|a| a.mailboxes.get(role).map(str::to_string))
}

/// `label` picked for `role` in its list on the account page of `account`.
fn pick_mailbox(
    settings: WindowHandle<SettingsWindow>,
    cx: &mut VisualTestContext,
    account: &str,
    role: nimbra_core::mail::Role,
    label: Option<&str>,
) {
    let pick = MailboxPick {
        account: account.to_string(),
        role,
        label: label.map(str::to_string),
        name: label.unwrap_or_default().to_string(),
        stop: "mailbox-trash",
    };
    settings
        .update(cx, |settings, _, cx| settings.pick_mailbox(pick, cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
}

/// Whether the dialog asking before a folder becomes Trash or Spam is open.
fn mailbox_asked(settings: WindowHandle<SettingsWindow>, cx: &mut VisualTestContext) -> bool {
    settings
        .read_with(cx, |settings, _| settings.confirm_mailbox.is_some())
        .expect("the Settings window is open")
}

#[test]
fn a_folder_picked_for_trash_asks_first_and_cancel_keeps_the_one_before() {
    use nimbra_core::mail::Role;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = account_page(&nimbra, cx);
    let id = ids[0].clone();
    // Trash asks first, and nothing changes until it is answered.
    pick_mailbox(settings, cx, &id, Role::Trash, Some("Old mail"));
    assert!(mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash), None);
    // Cancel: the server's own Trash still.
    settings
        .update(cx, |settings, _, cx| settings.cancel_mailbox(cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash), None);
    // Asked again, and confirmed: saved.
    pick_mailbox(settings, cx, &id, Role::Trash, Some("Old mail"));
    settings
        .update(cx, |settings, _, cx| settings.confirm_mailbox(cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash).as_deref(), Some("Old mail"));
    // Spam asks too, and Cancel keeps the Trash picked before as it was.
    pick_mailbox(settings, cx, &id, Role::Spam, Some("Old mail"));
    assert!(mailbox_asked(settings, cx));
    settings
        .update(cx, |settings, _, cx| settings.cancel_mailbox(cx))
        .expect("the Settings window is open");
    cx.run_until_parked();
    assert_eq!(saved_mailbox(&id, Role::Spam), None);
    assert_eq!(saved_mailbox(&id, Role::Trash).as_deref(), Some("Old mail"));
    // Back to the server's own Trash, and a folder for Archive: neither asks.
    pick_mailbox(settings, cx, &id, Role::Trash, None);
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(saved_mailbox(&id, Role::Trash), None);
    pick_mailbox(settings, cx, &id, Role::Archive, Some("Old mail"));
    assert!(!mailbox_asked(settings, cx));
    assert_eq!(
        saved_mailbox(&id, Role::Archive).as_deref(),
        Some("Old mail")
    );
}

#[test]
fn tags_and_folders_with_a_job_of_the_servers_are_not_offered() {
    use nimbra_core::mail::Role;
    let labels = vec![
        mail::Label::new("work", "Work"),
        mail::Label::tag("urgent", "Urgent"),
        // The server's own Trash, a label while another folder does its job.
        mail::Label::new("deleted", "Deleted Items"),
        mail::Label::new("archive-2024", "Archive 2024"),
    ];
    let doing = vec![
        (Role::Trash, mail::Label::new("bin", "Bin")),
        (Role::Sent, mail::Label::new("sent", "Sent Items")),
    ];
    let mut chosen = nimbra_core::settings::Mailboxes::default();
    chosen.set(Role::Trash, Some("bin"));
    let server = vec!["deleted".to_string(), "sent".to_string()];
    let offered = |role| -> Vec<String> {
        offered_folders(&labels, &doing, &server, &chosen, role)
            .into_iter()
            .map(|l| l.id)
            .collect()
    };
    // Not the tag, nor the server's Trash or Sent; the one picked for Trash only there.
    assert_eq!(offered(Role::Archive), ["archive-2024", "work"]);
    assert_eq!(offered(Role::Trash), ["archive-2024", "bin", "work"]);
    assert_eq!(offered(Role::Spam), ["archive-2024", "work"]);
}

#[test]
fn a_choice_for_an_account_not_shown_builds_its_connection_again() {
    use nimbra_core::mail::Role;
    let (work, home) = (
        server_with("me@work.example", "w1"),
        server_with("me@home.example", "h1"),
    );
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[work, home.clone()]);
    let connected = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.others
                .get(&ids[1])
                .map(|c| Arc::as_ptr(c) as *const () as usize)
        })
    };
    for _ in 0..50 {
        if connected(cx).is_some() {
            break;
        }
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
    }
    let was = Arc::as_ptr(&home) as *const () as usize;
    assert_eq!(connected(cx), Some(was));
    // Its saved sign-in now reads a connection of its own, to tell the two apart.
    let again = server_with("me@home.example", "h1");
    let now = Arc::as_ptr(&again) as *const () as usize;
    crate::app::app_tests::sign_in_anew(&ids[1], again);
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&ids[1], Role::Archive, Some("Old mail".into()), cx)
    });
    cx.run_until_parked();
    assert_eq!(connected(cx), Some(now));
    // The account shown kept its own.
    let shown = nimbra.read_with(cx, |n, _| n.account_id.clone());
    assert_eq!(shown, ids[0]);
    assert_eq!(
        saved_mailbox(&ids[1], Role::Archive).as_deref(),
        Some("Old mail")
    );
}

#[test]
fn a_folder_picked_comes_back_with_a_backup_and_a_launch() {
    use nimbra_core::mail::Role;
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let id = ids[0].clone();
    let chosen = |cx: &mut VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            n.settings
                .accounts
                .iter()
                .find(|a| a.id == id)
                .and_then(|a| a.mailboxes.get(Role::Archive).map(str::to_string))
        })
    };
    nimbra.update(cx, |n, cx| {
        n.set_mailbox(&id, Role::Archive, Some("Old mail".into()), cx)
    });
    cx.run_until_parked();
    // Saved, as the next launch reads it.
    assert_eq!(
        saved_mailbox(&id, Role::Archive).as_deref(),
        Some("Old mail")
    );
    // Exported, then the server's own picked again, then imported: back.
    let settings = open_settings(&nimbra, cx);
    let file = crate::folders::data()
        .expect("the tests' folder")
        .join(nimbra_core::backup::FILE_NAME);
    press(settings, cx, "backup-export", "space");
    let saved_to = file.clone();
    cx.simulate_new_path_selection(move |_| Some(saved_to));
    cx.run_until_parked();
    assert!(file.exists());
    nimbra.update(cx, |n, cx| n.set_mailbox(&id, Role::Archive, None, cx));
    cx.run_until_parked();
    assert_eq!(chosen(cx), None);
    press(settings, cx, "backup-import", "space");
    let picked = file.clone();
    cx.simulate_path_prompt_response(move |_| Some(vec![picked]));
    cx.run_until_parked();
    keys(settings, cx, "enter");
    assert_eq!(chosen(cx).as_deref(), Some("Old mail"));
    assert_eq!(
        saved_mailbox(&id, Role::Archive).as_deref(),
        Some("Old mail")
    );
}

#[test]
fn notifications_mutes_a_space_and_keeps_one_off_the_badge() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _ids, nimbra, cx, work, home) =
        crate::app::spaces_tests::launched_in_spaces(&mut app);
    nimbra.update(cx, |n, _| n.settings.dock_badge = true);
    let settings = open_settings(&nimbra, cx);
    settings
        .update(cx, |s, _, cx| {
            s.tab = Tab::Notifications;
            cx.notify();
        })
        .expect("the Settings window is open");
    cx.run_until_parked();
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(2400.)));
    settle(&mut scx, 2);
    let click = |scx: &mut VisualTestContext, what: &str| {
        let at = bounds_of(scx, what.to_string()).center();
        scx.simulate_click(at, gpui::Modifiers::none());
        settle(scx, 1);
    };
    // Spaces in their order: Home, then Work. Work off the badge, Home muted.
    click(&mut scx, "badge-space-1");
    click(&mut scx, "mute-space-0");
    nimbra.read_with(&scx, |n, _| {
        assert!(n.settings.unbadged_spaces.contains(&work));
        assert!(!n.settings.muted_spaces.contains(&work));
        assert!(n.settings.muted_spaces.contains(&home));
        assert!(!n.settings.unbadged_spaces.contains(&home));
    });
    // Muted, Home's badge switch is inert: a click changes nothing.
    click(&mut scx, "badge-space-0");
    nimbra.read_with(&scx, |n, _| {
        assert!(!n.settings.unbadged_spaces.contains(&home))
    });
    // And back.
    click(&mut scx, "badge-space-1");
    click(&mut scx, "mute-space-0");
    nimbra.read_with(&scx, |n, _| {
        assert!(n.settings.unbadged_spaces.is_empty());
        assert!(n.settings.muted_spaces.is_empty());
    });
}

#[test]
fn notifications_lists_no_spaces_without_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, settings, mut scx) = no_spaces_page(&mut app);
    settings
        .update(&mut scx, |s, _, cx| {
            s.tab = Tab::Notifications;
            cx.notify();
        })
        .expect("the Settings window is open");
    settle(&mut scx, 2);
    assert!(scx.debug_bounds("mute-space-0").is_none());
    assert!(scx.debug_bounds("badge-space-0").is_none());
}

#[test]
fn the_results_keep_their_gap_above_the_first_and_below_the_last_while_scrolling() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let settings = open_settings(&nimbra, cx);
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    // Short, so the results scroll.
    scx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(420.)));
    search_for(settings, cx, "a");
    settle(&mut scx, 2);
    let ids: Vec<&str> = settings
        .read_with(cx, |s, cx| {
            s.available_hits(cx).iter().map(|h| h.id).collect()
        })
        .unwrap();
    assert!(ids.len() > 10, "enough results to scroll");
    let bounds = |scx: &mut VisualTestContext, id: &str| {
        // The selector a result is drawn with; a test may leak its few names.
        let name: &'static str = Box::leak(format!("settings-result-{id}").into_boxed_str());
        scx.debug_bounds(name).unwrap()
    };
    let list = scx.debug_bounds("settings-results").unwrap();
    let (top, bottom) = (crate::ui::to_screen(5.), crate::ui::to_screen(12.));
    let near = gpui::px(1.);
    // Down to the last: its gap below is the list's padding, as at the end of the list.
    for _ in 0..ids.len() {
        keys(settings, cx, "down");
        settle(&mut scx, 1);
    }
    let last = bounds(&mut scx, ids[ids.len() - 1]);
    assert!(
        (list.bottom() - last.bottom() - bottom).abs() <= near,
        "below the last: {:?}",
        list.bottom() - last.bottom()
    );
    // And back up to the first: the gap above it is as before any scrolling.
    for _ in 1..ids.len() {
        keys(settings, cx, "up");
        settle(&mut scx, 1);
    }
    let first = bounds(&mut scx, ids[0]);
    assert!(
        (first.top() - list.top() - top).abs() <= near,
        "above the first: {:?}",
        first.top() - list.top()
    );
}
