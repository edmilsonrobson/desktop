//! Settings › Notifications on a Mac. The system can accept a notification
//! without showing a banner. Only the person looking at the screen can confirm it.
use crate::notify::{Access, TestStatus};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Step {
    #[default]
    Start,
    Asking,
    Waiting,
    Checking,
    Rechecked,
    Unavailable,
    Sending,
    Confirm,
    Troubleshoot,
    Failed,
    Done,
}

#[derive(Default)]
pub(super) struct Guide {
    step: Step,
    revision: u64,
}

impl Guide {
    pub(super) fn reset(&mut self) {
        self.revision += 1;
        self.step = Step::Start;
    }

    fn begin(&mut self, step: Step) -> Option<u64> {
        if matches!(self.step, Step::Asking | Step::Checking | Step::Sending) {
            return None;
        }
        self.revision += 1;
        self.step = step;
        Some(self.revision)
    }

    fn finish(&mut self, revision: u64, step: Step) {
        if revision == self.revision {
            self.step = step;
        }
    }

    fn observe(&mut self, access: Access) {
        match (access, self.step) {
            (Access::Ready, Step::Waiting | Step::Rechecked) => self.reset(),
            (status, Step::Confirm | Step::Troubleshoot | Step::Done | Step::Failed)
                if status != Access::Ready =>
            {
                self.reset()
            }
            _ => {}
        }
    }
}

fn after_test(status: TestStatus) -> Step {
    match status {
        TestStatus::Accepted => Step::Confirm,
        TestStatus::Blocked => Step::Waiting,
        TestStatus::Failed => Step::Failed,
        TestStatus::Sending => Step::Sending,
    }
}

#[cfg(target_os = "macos")]
use super::*;

#[cfg(target_os = "macos")]
#[derive(Clone, Copy)]
enum Action {
    Allow,
    Settings,
    Check,
    Test,
    Seen,
    Missing,
}

#[cfg(target_os = "macos")]
impl SettingsWindow {
    pub(super) fn notification_setup(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        use Action::*;
        let access = crate::notify::access();
        self.guide.observe(access);
        let step = self.guide.step;
        let empty = SharedString::default();
        let (title, detail, primary, secondary) = match (access, step) {
            (_, Step::Asking) => (
                t!("settings-guide-prompt"),
                t!("settings-guide-prompt-detail"),
                None,
                None,
            ),
            (_, Step::Checking) | (Access::Checking, _) => {
                (t!("settings-guide-checking"), empty, None, None)
            }
            (_, Step::Sending) => (t!("settings-notification-testing"), empty, None, None),
            (Access::Unbundled, _) => (t!("settings-guide-bundle"), empty, None, None),
            (Access::Failed, _) | (_, Step::Unavailable) => (
                t!("settings-guide-unavailable"),
                t!("settings-guide-manual"),
                Some(Check),
                Some(Settings),
            ),
            (Access::NotAsked, _) => (
                t!("settings-guide-ask"),
                t!("settings-guide-ask-detail"),
                Some(Allow),
                None,
            ),
            (Access::Denied | Access::Quiet, _) => {
                let (title, detail) = if access == Access::Denied {
                    (
                        t!("settings-guide-blocked"),
                        t!("settings-guide-allow-detail"),
                    )
                } else {
                    (
                        t!("settings-guide-quiet"),
                        t!("settings-guide-banner-detail"),
                    )
                };
                if step == Step::Rechecked {
                    let still_off = if access == Access::Denied {
                        t!("settings-guide-still-blocked")
                    } else {
                        t!("settings-guide-still-quiet")
                    };
                    (still_off, detail, Some(Check), Some(Settings))
                } else if step == Step::Waiting {
                    (title, detail, Some(Check), Some(Settings))
                } else {
                    (title, detail, Some(Settings), None)
                }
            }
            (Access::Ready, Step::Confirm) => (
                t!("settings-guide-confirm"),
                empty,
                Some(Seen),
                Some(Missing),
            ),
            (Access::Ready, Step::Troubleshoot) => (
                t!("settings-guide-missing"),
                t!("settings-guide-focus"),
                Some(Test),
                Some(Settings),
            ),
            (Access::Ready, Step::Failed) => (
                t!("settings-notification-failed"),
                empty,
                Some(Test),
                Some(Settings),
            ),
            (Access::Ready, Step::Done) => (t!("settings-guide-done"), empty, Some(Test), None),
            (Access::Ready, _) => (
                t!("settings-guide-ready"),
                t!("settings-guide-test-detail"),
                Some(Test),
                None,
            ),
        };
        // Keep both controls below the instructions so long translations wrap in a
        // narrow window. Use the same tab stops and buttons as the other settings.
        let mut actions = div().flex().flex_wrap().gap(dp(8.));
        for (index, action) in primary.into_iter().chain(secondary).enumerate() {
            let (id, label) = match action {
                Allow => ("guide-allow", t!("settings-guide-allow")),
                Settings => ("guide-open", t!("settings-guide-open")),
                Check => ("guide-check", t!("settings-guide-check")),
                Test => (
                    "guide-test",
                    setting!(
                        Notifications,
                        "guide-test",
                        "settings-notification-send-test",
                        keywords = ["banner", "permission", "alerts"],
                        target_id = |_| "notify".into()
                    )
                    .label(),
                ),
                Seen => ("guide-seen", t!("settings-guide-seen")),
                Missing => ("guide-missing", t!("settings-guide-not-seen")),
            };
            let kind = if index > 0 || step == Step::Done {
                ButtonKind::Secondary
            } else {
                ButtonKind::Primary
            };
            actions = actions.child(
                button(t, kind, &label, None)
                    .id(id)
                    .stop(self.stops.get(id, cx), t)
                    .press_soft()
                    .on_click(cx.listener(move |this, _, _, cx| this.setup_action(action, cx))),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(dp(5.))
            .px(dp(16.))
            .py(dp(14.))
            .child(div().font_weight(FontWeight::MEDIUM).child(title))
            .when(!detail.is_empty(), |d| d.child(meta(detail, t.text2)))
            .when(primary.is_some(), |d| d.child(actions.mt(dp(5.))))
            .into_any_element()
    }

    fn setup_action(&mut self, action: Action, cx: &mut Context<Self>) {
        use Action::*;
        let settings = &self.owner.read(cx).settings;
        if !settings.notifications {
            return;
        }
        let sound = settings.notify_sound;
        let next = match action {
            Settings => Step::Waiting,
            Allow => Step::Asking,
            Check => Step::Checking,
            Test => after_test(TestStatus::Sending),
            Seen => Step::Done,
            Missing => Step::Troubleshoot,
        };
        let Some(revision) = self.guide.begin(next) else {
            return;
        };
        cx.notify();
        match action {
            // Coming back to Nimbra reads the permission again (Settings' activation).
            Settings => {
                if !crate::notify::open_notification_settings() {
                    self.guide.finish(revision, Step::Unavailable);
                }
            }
            Seen | Missing => {}
            Allow | Check | Test => {
                cx.spawn(async move |this, cx| {
                    let result = match action {
                        Allow => match crate::notify::authorize().await {
                            Some(_) => Step::Start,
                            None => Step::Unavailable,
                        },
                        Check => match crate::notify::query_settings(false).await {
                            Ok(Access::Denied | Access::Quiet) => Step::Rechecked,
                            Ok(_) => Step::Start,
                            Err(_) => Step::Unavailable,
                        },
                        Test => after_test(crate::notify::send_test(sound).await),
                        _ => unreachable!(),
                    };
                    this.update(cx, |this, cx| {
                        this.guide.finish(revision, result);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returning_from_system_settings_does_not_send_a_test() {
        let mut guide = Guide::default();
        guide.begin(Step::Waiting);
        guide.observe(Access::Denied);
        assert_eq!(guide.step, Step::Waiting);
        guide.observe(Access::Ready);
        assert_eq!(guide.step, Step::Start);
    }

    #[test]
    fn rechecking_keeps_instructions_until_banners_are_enabled() {
        let mut guide = Guide::default();
        let request = guide.begin(Step::Checking).unwrap();
        guide.finish(request, Step::Rechecked);
        for access in [Access::Denied, Access::Quiet] {
            guide.observe(access);
            assert_eq!(guide.step, Step::Rechecked);
        }
        guide.observe(Access::Ready);
        assert_eq!(guide.step, Step::Start);
    }

    #[test]
    fn acceptance_alone_does_not_confirm_a_banner() {
        assert_eq!(after_test(TestStatus::Accepted), Step::Confirm);
        assert_eq!(after_test(TestStatus::Blocked), Step::Waiting);
        assert_eq!(after_test(TestStatus::Failed), Step::Failed);
        assert_eq!(after_test(TestStatus::Sending), Step::Sending);
        for step in [Step::Confirm, Step::Troubleshoot, Step::Done] {
            let mut guide = Guide::default();
            guide.begin(step);
            guide.observe(Access::Ready);
            assert_eq!(guide.step, step);
            guide.observe(Access::Quiet);
            assert_eq!(guide.step, Step::Start);
        }
    }

    #[test]
    fn duplicate_clicks_and_old_results_cannot_advance_setup() {
        for busy in [Step::Checking, Step::Asking, Step::Sending] {
            let mut guide = Guide::default();
            let request = guide.begin(busy).unwrap();
            assert!(guide.begin(busy).is_none());
            guide.reset();
            guide.finish(request, Step::Confirm);
            assert_eq!(guide.step, Step::Start);
        }
        let mut guide = Guide::default();
        guide.begin(Step::Unavailable);
        guide.observe(Access::Ready);
        assert_eq!(guide.step, Step::Unavailable);
    }
}
