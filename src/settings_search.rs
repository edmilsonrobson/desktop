//! Settings sidebar search. Only the query and language affect matching.
//! Recheck availability when drawing or choosing a result.
//!
//! The keyboard: ⌘F or Ctrl+F puts it in the field. There, ↓ goes to the first result, or
//! with no query to the first section; ↑ and ↓ move through the results, ↑ from the first
//! back to the field; Return goes to the result picked (the first while the field is the
//! place); Escape clears the query and gives the sections the keyboard again.
use super::*;

impl SettingsWindow {
    pub(super) fn search_field(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let focus = self.sidebar_search.read(cx).focus_handle(cx);
        div()
            .debug_selector(|| "settings-search".into())
            .flex()
            .flex_none()
            .items_center()
            .mx(dp(12.))
            .mt(dp(3.))
            .mb(dp(6.))
            .h(dp(34.))
            .px(dp(10.))
            .gap(dp(8.))
            .rounded(dp(9.))
            .bg(t.hover)
            .border_1()
            .border_color(t.border)
            .text_color(t.text)
            .cursor(gpui::CursorStyle::IBeam)
            .relative()
            .child(icon("search", 16., t.text3))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .child(self.sidebar_search.clone()),
            )
            .when(!self.sidebar_search.read(cx).text().is_empty(), |d| {
                d.child(
                    div()
                        .id("settings-search-clear")
                        .stop(self.stops.get("settings-search-clear", cx), t)
                        .role(gpui::Role::Button)
                        .aria_label(t!("search-clear"))
                        .debug_selector(|| "settings-search-clear".into())
                        .size(dp(18.))
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .rounded(dp(5.))
                        .cursor_pointer()
                        .hover(|s| s.bg(t.selected))
                        .tooltip(tip(t.dark, t!("search-clear"), "Esc"))
                        .child(icon("x", 12., t.text3))
                        // Return or Space on it, or a click: the field again, empty.
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.clear_search(cx);
                            window.focus(&this.sidebar_search.read(cx).focus_handle(cx), cx);
                        })),
                )
            })
            .child(settings_keys::ring(&focus, 9., t))
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
            })
    }

    pub(super) fn refresh_search(&mut self, cx: &mut Context<Self>) {
        self.search_hits = settings_metadata::search(&self.sidebar_search.read(cx).text());
        self.search_at = None;
        self.search_scroll.scroll_to_item(0);
    }

    /// ⌘F or Ctrl+F: the search field has the keyboard, its query selected to type over;
    /// in a window too narrow for both, the sections come back in place of the page. Not
    /// while a dialog is open or a key is being typed for a shortcut.
    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog_open() || self.record.is_some() {
            return;
        }
        crate::ui::set_keyboard_focus(true);
        if self.single {
            self.listing = true;
        }
        self.search_at = None;
        self.sidebar_search
            .update(cx, |input, cx| input.select_all_text(cx));
        window.focus(&self.sidebar_search.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    /// The sections have the keyboard again, on the section shown, once they are drawn in
    /// place of the results.
    pub(super) fn focus_sections(&mut self, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        self.pending_focus = Some(self.sidebar_focus.clone());
        cx.notify();
    }

    /// ↓ in the field with no query: the first section, shown and holding the sections'
    /// focus, as if ↑ had been pressed there until the top.
    fn enter_first_section(&mut self, cx: &mut Context<Self>) {
        let listing = self.listing;
        self.show(Tab::DRAWN[0], None, cx);
        self.listing = listing;
        self.focus_sections(cx);
    }

    /// A Return or Space repeating from being held down, on the control a result chosen
    /// with Return focused: kept from that control. GPUI presses a focused control when
    /// the key comes up after a key-down on it, and the repeats would be that key-down.
    /// A fresh key press ends the guard.
    pub(super) fn held_on_jump(&mut self, event: &gpui::KeyDownEvent, window: &mut Window) {
        let Some(target) = &self.search_jump else {
            return;
        };
        let stroke = &event.keystroke;
        let activation =
            matches!(stroke.key.as_str(), "enter" | "space") && !stroke.modifiers.modified();
        if event.is_held && activation && target.is_focused(window) {
            window.prevent_default();
        } else if !event.is_held {
            self.search_jump = None;
        }
    }

    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) -> bool {
        if self.sidebar_search.read(cx).text().is_empty() {
            return false;
        }
        self.sidebar_search
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.search_hits.clear();
        self.search_at = None;
        cx.notify();
        true
    }

    // Account and platform availability can change while the query stays put.
    pub(super) fn available_hits(&self, cx: &App) -> Vec<&'static SettingMeta> {
        let owner = self.owner.read(cx);
        self.search_hits
            .iter()
            .copied()
            .filter(|s| s.is_available(owner))
            .collect()
    }

    pub(super) fn search_event(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        if matches!(event, InputEvent::Changed) {
            self.refresh_search(cx);
            cx.notify();
            return;
        }
        if self.sidebar_search.read(cx).text().trim().is_empty() {
            if matches!(event, InputEvent::Down) {
                self.enter_first_section(cx);
            }
            return;
        }
        let hits = self.available_hits(cx);
        let count = hits.len();
        if count == 0 {
            return;
        }
        let at = self.search_at.map(|at| at.min(count - 1));
        match event {
            InputEvent::Down => {
                let next = at.map_or(0, |at| (at + 1).min(count - 1));
                self.search_at = Some(next);
                self.search_scroll.scroll_to_item(next);
            }
            // From the first result, back to the field.
            InputEvent::Up => {
                self.search_at = at.and_then(|at| at.checked_sub(1));
                self.search_scroll
                    .scroll_to_item(self.search_at.unwrap_or(0));
            }
            InputEvent::Enter => self.choose_result(hits[at.unwrap_or(0)], true, cx),
            _ => return,
        }
        cx.notify();
    }

    /// The page with `setting`, its control focused and scrolled into view. `by_key` when
    /// Return chose it: the key, still down, is kept from pressing that control.
    pub(super) fn choose_result(
        &mut self,
        setting: &SettingMeta,
        by_key: bool,
        cx: &mut Context<Self>,
    ) {
        if self.dialog_open() || self.record.is_some() || !setting.is_available(self.owner.read(cx))
        {
            return;
        }
        if setting.tab == Tab::Accounts {
            self.editing_account = None;
        }
        if setting.tab == Tab::Shortcuts {
            self.sc_search
                .update(cx, |input, cx| input.set(String::new(), 0, cx));
        }
        self.show(setting.tab, None, cx);
        // Use the same scroll and focus ring as keyboard navigation. Never click the control.
        crate::ui::set_keyboard_focus(true);
        let target = self.stops.handle(setting.target(self.owner.read(cx)), cx);
        self.search_jump = by_key.then(|| target.clone());
        self.pending_focus = Some(target);
        self.stops.reveal();
    }

    pub(super) fn search_results(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let hits = self.available_hits(cx);
        let selected_index = self
            .search_at
            .map(|at| at.min(hits.len().saturating_sub(1)));
        div()
            .id("settings-results")
            .role(gpui::Role::ListBox)
            .aria_label(t!("settings-search"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(dp(0.))
            .overflow_y_scroll()
            .track_scroll(&self.search_scroll)
            .px(dp(12.))
            .pt(dp(3.))
            .pb(dp(12.))
            .gap(dp(2.))
            .when(hits.is_empty(), |d| {
                d.child(
                    div()
                        .debug_selector(|| "settings-search-empty".into())
                        .p(dp(10.))
                        .text_color(t.text3)
                        .child(t!("settings-search-empty")),
                )
            })
            .children(hits.into_iter().enumerate().map(|(i, setting)| {
                let selected = selected_index == Some(i);
                div()
                    .id(("settings-result", i))
                    // Its section and its name, as drawn; picked by ↑ and ↓ as selected.
                    .role(gpui::Role::ListBoxOption)
                    .aria_label(format!("{}, {}", setting.tab.label(), setting.label()))
                    .aria_selected(selected)
                    .debug_selector(|| format!("settings-result-{}", setting.id))
                    .flex()
                    .flex_none()
                    .items_start()
                    .gap(dp(10.))
                    .px(dp(10.))
                    .py(dp(8.))
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .when(selected, |d| d.bg(t.selected))
                    .when(!selected, |d| d.hover(|s| s.bg(t.hover)))
                    .press(t)
                    .child(div().flex_none().pt(dp(1.)).child(icon(
                        setting.tab.icon(),
                        16.,
                        if selected { t.violet } else { t.text2 },
                    )))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .flex()
                            .flex_col()
                            .gap(dp(2.))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text)
                                    .child(setting.tab.label()),
                            )
                            .child(meta(setting.label(), t.text2)),
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.choose_result(setting, false, cx)),
                    )
            }))
    }
}
