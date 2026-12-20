//! A setting declares its searchable text at the row, even on an unopened page.
//! The declaration is static. Rendering the row never adds a second entry.

use std::sync::LazyLock;

use super::{Nimbra, Tab, keys_stop};
use crate::app::labels::search_fold;
use crate::i18n;
use gpui::{ElementId, SharedString};

pub(super) struct SettingMeta {
    pub(super) id: &'static str,
    pub(super) tab: Tab,
    pub(super) label: &'static str,
    pub(super) detail: Option<&'static str>,
    pub(super) keywords: &'static [&'static str],
    pub(super) target_id: Option<fn(&Nimbra) -> ElementId>,
    pub(super) available: Option<fn(&Nimbra) -> bool>,
}

impl SettingMeta {
    pub(super) fn target(&self, n: &Nimbra) -> ElementId {
        self.target_id
            .map_or_else(|| self.id.into(), |target| target(n))
    }

    pub(super) fn is_available(&self, n: &Nimbra) -> bool {
        // An account form owns its page until it is completed or dismissed.
        if self.tab == Tab::Accounts
            && n.account_sheet
                .as_ref()
                .is_some_and(|sheet| sheet.in_settings)
        {
            return false;
        }
        self.available.is_none_or(|check| check(n))
    }

    // The language can change while Settings is open.
    pub(super) fn label(&self) -> SharedString {
        i18n::lookup(self.label, None)
    }

    pub(super) fn detail(&self) -> SharedString {
        self.detail
            .map(|key| i18n::lookup(key, None))
            .unwrap_or_default()
    }
}

inventory::collect!(&'static SettingMeta);

/// Shortcuts already have a table. Keep the generated IDs and translation
/// keys for the life of the app, and resolve the language just like other rows.
static SHORTCUT_KEYS: LazyLock<Vec<(SharedString, String)>> = LazyLock::new(|| {
    crate::shortcuts::TABLE
        .iter()
        .map(|action| (keys_stop(action.id), action.name_key()))
        .collect()
});
static SHORTCUTS: LazyLock<Vec<SettingMeta>> = LazyLock::new(|| {
    SHORTCUT_KEYS
        .iter()
        .map(|(id, label)| SettingMeta {
            id,
            tab: Tab::Shortcuts,
            label,
            detail: None,
            keywords: &["keyboard", "keybinding"],
            target_id: None,
            available: None,
        })
        .collect()
});

pub(super) fn all() -> impl Iterator<Item = &'static SettingMeta> {
    inventory::iter::<&'static SettingMeta>
        .into_iter()
        .copied()
        .chain(SHORTCUTS.iter())
}

/// The row and search share one definition. `target_id` can point to a parent
/// control that stays visible. `available` excludes unsupported settings.
macro_rules! setting {
    (@optional) => { None };
    (@optional $value:expr) => { Some($value) };
    ($tab:ident, $id:literal, $label:literal $(, $detail:literal)?
        $(, keywords = [$($keyword:literal),*])?
        $(, target_id = $target:expr)?
        $(, available = $available:expr)? $(,)?
    ) => {{
        static SETTING: SettingMeta = SettingMeta {
            tab: Tab::$tab,
            id: $id,
            label: $label,
            detail: setting!(@optional $($detail)?),
            keywords: &[$($($keyword),*)?],
            target_id: setting!(@optional $($target)?),
            available: setting!(@optional $($available)?),
        };
        inventory::submit!(&SETTING);
        &SETTING
    }};
}
pub(super) use setting;

/// All words must match, in any order. Prefer the title, breaking ties by
/// sidebar order and id because inventory has no defined order.
pub(super) fn search(query: &str) -> Vec<&'static SettingMeta> {
    let query = search_fold(query);
    if query.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for setting in all() {
        let title = search_fold(&setting.label());
        let rank = if title == query {
            0
        } else if title.starts_with(&query) {
            1
        } else if query.split_whitespace().all(|word| title.contains(word)) {
            2
        } else {
            let other = search_fold(&format!(
                "{} {} {}",
                setting.tab.label(),
                setting.detail(),
                setting.keywords.join(" ")
            ));
            if !query
                .split_whitespace()
                .all(|word| title.contains(word) || other.contains(word))
            {
                continue;
            }
            3
        };
        hits.push((rank, setting));
    }
    hits.sort_by_key(|&(rank, setting)| {
        (
            rank,
            Tab::DRAWN.iter().position(|&tab| tab == setting.tab),
            setting.id,
        )
    });
    hits.into_iter().map(|(_, setting)| setting).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn setting_ids_are_unique_and_english_text_needs_no_row_data() {
        let english = i18n::tests::entries(i18n::Language::English, i18n::Os::CURRENT);
        let mut ids = HashSet::new();
        for setting in all() {
            assert!(
                ids.insert(setting.id),
                "duplicate setting id: {}",
                setting.id
            );
            for key in [Some(setting.label), setting.detail].into_iter().flatten() {
                let Some(variables) = english.get(key) else {
                    panic!("{} has no English message for {key}", setting.id);
                };
                // lookup supplies $os, but search has none of the row's runtime values.
                assert!(
                    variables.iter().all(|v| v == "os"),
                    "{} cannot search {key} with variables {variables:?}",
                    setting.id
                );
            }
        }
    }

    #[test]
    fn every_title_is_searchable_before_opening_a_window() {
        for entry in all() {
            assert!(
                search(&entry.label()).iter().any(|hit| hit.id == entry.id),
                "{}",
                entry.id
            );
        }
    }

    #[test]
    fn words_can_span_the_title_detail_section_and_keywords() {
        let query = format!(
            "  THRÉADS  {} {} {}",
            t!("settings-conversations-detail"),
            Tab::Appearance.label(),
            t!("settings-conversations")
        );
        assert_eq!(search(&query)[0].id, "conversations");
        assert_eq!(search("audio")[0].id, "sound");
        assert!(search("   ").is_empty());
        assert!(search("threads nowhere-xyz").is_empty());
    }
}
