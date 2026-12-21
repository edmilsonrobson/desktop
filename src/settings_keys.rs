//! Settings from the keyboard alone, the same on macOS, Windows and Linux: Tab and
//! Shift-Tab go through every control in order, Return or Space presses the focused one
//! (GPUI clicks a focused element on either), the arrows move through the sections, a
//! segmented choice's options, a list and a row to reorder, and the page keys jump between
//! sections (⌘1-9 and ⌘[ ⌘] on a Mac; Ctrl+1-9, Ctrl+Tab and Ctrl+Page Up/Down elsewhere),
//! and ⌘F (Ctrl+F elsewhere) goes to the search field above the sections.
//!
//! Each control is a stop: a focus handle kept per control (`Stops`), so the focus stays on
//! it from one frame to the next and can be given back to it (after a dialog, say). The
//! ring around the focused control shows only once a key moved the focus
//! (`ui::keyboard_focus`), and a control the keyboard moves to is scrolled into view.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Div, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyBinding, ParentElement,
    ScrollHandle, Stateful, Styled, Window, actions, canvas, px,
};

use crate::theme::Theme;
use crate::ui::{keyboard_focus, to_screen};

actions!(
    settings_keys,
    [
        /// Tab: the next control.
        FocusNext,
        /// Shift-Tab: the control before.
        FocusPrev,
        /// The next section (↓ in the sections, ⌘] or Ctrl+Tab anywhere).
        PageNext,
        /// The section before (↑ in the sections, ⌘[ or Ctrl+Shift+Tab anywhere).
        PagePrev,
        /// → or Return in the sections: into the section's first control.
        IntoPage,
        /// → in a segmented choice: the next option.
        OptionNext,
        /// ← in a segmented choice: the option before.
        OptionPrev,
        /// ↑ on a row's grip: the row moves up.
        MoveUp,
        /// ↓ on a row's grip: the row moves down.
        MoveDown,
        /// ↑ in an open list: the item before.
        ListUp,
        /// ↓ in an open list: the next item.
        ListDown,
        /// Return or Space in an open list: the item picked.
        ListChoose,
        /// ⌘F or Ctrl+F anywhere in Settings: into the search field above the sections.
        FocusSearch,
    ]
);

/// ⌘1-9 or Ctrl+1-9: the section at this place in the sidebar.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = settings_keys, no_json)]
pub(crate) struct ShowPage(pub usize);

/// The Settings window's keys (in its `Settings` context, and the sidebar's, a segmented
/// choice's, a grip's and an open list's).
pub(crate) fn bindings() -> Vec<KeyBinding> {
    let settings = Some("Settings");
    let sidebar = Some("SettingsSidebar");
    let choice = Some("SettingsChoice");
    let grip = Some("SettingsGrip");
    let list = Some("SettingsList");
    let mut keys = vec![
        KeyBinding::new("tab", FocusNext, settings),
        KeyBinding::new("shift-tab", FocusPrev, settings),
        KeyBinding::new("down", PageNext, sidebar),
        KeyBinding::new("up", PagePrev, sidebar),
        KeyBinding::new("right", IntoPage, sidebar),
        KeyBinding::new("enter", IntoPage, sidebar),
        KeyBinding::new("right", OptionNext, choice),
        KeyBinding::new("left", OptionPrev, choice),
        KeyBinding::new("up", MoveUp, grip),
        KeyBinding::new("down", MoveDown, grip),
        KeyBinding::new("up", ListUp, list),
        KeyBinding::new("down", ListDown, list),
        KeyBinding::new("enter", ListChoose, list),
        KeyBinding::new("space", ListChoose, list),
        // ⌘ on a Mac, Ctrl elsewhere.
        crate::shortcuts::fixed("secondary-f", FocusSearch, settings),
    ];
    let (modifier, platform): (&str, &[(&str, bool)]) = if cfg!(target_os = "macos") {
        ("cmd", &[("cmd-]", true), ("cmd-[", false)])
    } else {
        (
            "ctrl",
            &[
                ("ctrl-tab", true),
                ("ctrl-shift-tab", false),
                ("ctrl-pagedown", true),
                ("ctrl-pageup", false),
            ],
        )
    };
    for page in 0..9 {
        keys.extend(
            KeyBinding::load_for_os(
                &format!("{modifier}-{}", page + 1),
                Box::new(ShowPage(page)),
                settings
                    .and_then(|c| gpui::KeyBindingContextPredicate::parse(c).ok())
                    .map(std::rc::Rc::new),
                None,
                crate::shortcuts::OS,
            )
            .ok(),
        );
    }
    for &(key, next) in platform {
        if next {
            keys.push(KeyBinding::new(key, PageNext, settings));
        } else {
            keys.push(KeyBinding::new(key, PagePrev, settings));
        }
    }
    keys
}

/// The focus handles of the Settings window's controls, one per control id, made the first
/// time the control is drawn and kept, so its focus outlives the frame; and the content's
/// scroll, which brings a control the keyboard moved to into view.
pub(super) struct Stops {
    handles: RefCell<HashMap<ElementId, FocusHandle>>,
    pub(super) scroll: ScrollHandle,
    /// Set when the keyboard moves the focus: the focused control scrolls into view once.
    reveal: Rc<Cell<bool>>,
}

/// One control's stop, for `Keyed::stop`.
pub(super) struct Stop {
    pub(super) focus: FocusHandle,
    scroll: ScrollHandle,
    reveal: Rc<Cell<bool>>,
    /// The control's corner radius, which the ring follows (8 unless `round` says).
    radius: f32,
}

impl Stop {
    /// A disabled control can be revealed by search but stays out of the Tab order.
    pub(super) fn tab_stop(mut self, enabled: bool) -> Self {
        self.focus = self.focus.tab_stop(enabled);
        self
    }

    /// The ring's corners for a control with these (a switch's 10.5, say).
    pub(super) fn round(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The ring of a pill (a control rounded in full): round ends, whatever its height.
    pub(super) fn pill(self) -> Self {
        self.round(f32::INFINITY)
    }
}

impl Stops {
    pub(super) fn new() -> Self {
        Self {
            handles: RefCell::default(),
            scroll: ScrollHandle::new(),
            reveal: Rc::default(),
        }
    }

    /// The control `id`'s stop (its handle made once).
    pub(super) fn get(&self, id: impl Into<ElementId>, cx: &mut App) -> Stop {
        Stop {
            focus: self.handle(id, cx),
            scroll: self.scroll.clone(),
            reveal: self.reveal.clone(),
            radius: 8.,
        }
    }

    /// The control `id`'s focus handle (made once).
    pub(super) fn handle(&self, id: impl Into<ElementId>, cx: &mut App) -> FocusHandle {
        self.handles
            .borrow_mut()
            .entry(id.into())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    /// The focused control is brought into view at the next frame (the keyboard moved to it).
    pub(super) fn reveal(&self) {
        self.reveal.set(true);
    }

    /// Only the focused control's layout clears the reveal request.
    #[cfg(test)]
    pub(super) fn revealed(&self) -> bool {
        !self.reveal.get()
    }

    /// An empty layer over a control (a text field, which is not a `Stop`) that scrolls it into
    /// view when the keyboard moves to it.
    pub(super) fn reveal_for(&self, focus: &FocusHandle) -> impl IntoElement {
        layer(
            focus.clone(),
            self.scroll.clone(),
            self.reveal.clone(),
            None,
        )
    }
}

/// The ring alone round a control whose focus is kept elsewhere (the sections').
pub(super) fn ring(focus: &FocusHandle, radius: f32, t: &Theme) -> impl IntoElement {
    let ring = Ring {
        color: t.violet,
        radius,
    };
    layer(
        focus.clone(),
        ScrollHandle::new(),
        Rc::default(),
        Some(ring),
    )
}

/// A control as a stop: focusable, its ring once the keyboard moves to it, scrolled into
/// view then.
pub(super) trait Keyed: Sized {
    /// A ring around the control, following its corners.
    fn stop(self, stop: Stop, t: &Theme) -> Self;
    /// A text link: underlined and brighter instead of a ring.
    fn stop_text(self, stop: Stop, t: &Theme) -> Self;
}

impl Keyed for Stateful<Div> {
    fn stop(self, stop: Stop, t: &Theme) -> Self {
        let Stop {
            focus,
            scroll,
            reveal,
            radius,
        } = stop;
        let ring = Ring {
            color: t.violet,
            radius,
        };
        self.track_focus(&focus)
            .relative()
            .child(layer(focus, scroll, reveal, Some(ring)))
    }

    fn stop_text(self, stop: Stop, t: &Theme) -> Self {
        let bright = t.text;
        let Stop {
            focus,
            scroll,
            reveal,
            ..
        } = stop;
        let shown = keyboard_focus();
        self.track_focus(&focus)
            .relative()
            .when(shown, |d| {
                d.focus(move |s| s.text_color(bright).underline())
            })
            .child(layer(focus, scroll, reveal, None))
    }
}

use gpui::prelude::FluentBuilder;

/// The focus ring: its colour, and the corners of the control it goes round.
#[derive(Clone, Copy)]
struct Ring {
    color: gpui::Hsla,
    radius: f32,
}

/// A layer the size of the control it is laid over: it draws the ring round the control
/// while it has the focus the keyboard moved to it (outside its edge, so the control's
/// own look is untouched), and scrolls `scroll` so the control shows whole when the
/// keyboard just moved there (`reveal`).
fn layer(
    focus: FocusHandle,
    scroll: ScrollHandle,
    reveal: Rc<Cell<bool>>,
    ring: Option<Ring>,
) -> impl IntoElement {
    let painted = focus.clone();
    canvas(
        move |bounds, window: &mut Window, _| {
            if !reveal.get() || !focus.is_focused(window) {
                return;
            }
            reveal.set(false);
            let view = scroll.bounds();
            let margin = px(24.);
            let mut offset = scroll.offset();
            if bounds.top() < view.top() + margin {
                offset.y += view.top() + margin - bounds.top();
            } else if bounds.bottom() > view.bottom() - margin {
                offset.y -= bounds.bottom() - (view.bottom() - margin);
            } else {
                return;
            }
            offset.y = offset.y.min(px(0.));
            scroll.set_offset(offset);
            // A refresh during prepaint is ignored. Draw the new offset next frame.
            window.request_animation_frame();
        },
        move |bounds, _, window, _| {
            let Some(ring) = ring else { return };
            if !keyboard_focus() || !painted.is_focused(window) {
                return;
            }
            // On the control's edge, no gap: the ring follows its shape exactly, as the
            // search field's own focused edge does.
            let gap = px(0.);
            let width = to_screen(2.);
            // The control's own corners, no rounder than half its height (a pill's).
            let half = bounds.size.height.min(bounds.size.width) / 2.;
            let corner = if ring.radius.is_finite() {
                to_screen(ring.radius).min(half)
            } else {
                half
            };
            window.paint_quad(gpui::quad(
                bounds.dilate(gap + width),
                corner + gap + width,
                gpui::transparent_black(),
                width,
                ring.color,
                gpui::BorderStyle::Solid,
            ));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
