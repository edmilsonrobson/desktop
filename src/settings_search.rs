//! Settings sidebar search. Only the query and language affect matching.
//! Recheck availability when drawing or choosing a result.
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
        self.search_at = 0;
        self.search_scroll.scroll_to_item(0);
    }

    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) -> bool {
        if self.sidebar_search.read(cx).text().is_empty() {
            return false;
        }
        self.sidebar_search
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.search_hits.clear();
        self.search_at = 0;
        cx.notify();
        true
    }

    // Account and platform availability can change while the query stays put.
    fn available_hits(&self, cx: &App) -> Vec<&'static SettingMeta> {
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
        let hits = self.available_hits(cx);
        let count = hits.len();
        if count == 0 {
            return;
        }
        self.search_at = self.search_at.min(count - 1);
        match event {
            InputEvent::Up | InputEvent::Down => {
                self.search_at = if matches!(event, InputEvent::Up) {
                    (self.search_at + count - 1) % count
                } else {
                    (self.search_at + 1) % count
                };
                self.search_scroll.scroll_to_item(self.search_at);
            }
            InputEvent::Enter => self.choose_result(hits[self.search_at], cx),
            _ => return,
        }
        cx.notify();
    }

    pub(super) fn choose_result(&mut self, setting: &SettingMeta, cx: &mut Context<Self>) {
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
        self.pending_focus = Some(self.stops.handle(setting.target(self.owner.read(cx)), cx));
        self.stops.reveal();
    }

    pub(super) fn search_results(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let hits = self.available_hits(cx);
        let selected_index = self.search_at.min(hits.len().saturating_sub(1));
        div()
            .id("settings-results")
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
                let selected = i == selected_index;
                div()
                    .id(("settings-result", i))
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
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_result(setting, cx)))
            }))
    }
}
