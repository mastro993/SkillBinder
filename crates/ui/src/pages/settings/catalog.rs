//! What Settings lists: its sections, each a few groups of rows, and the search that narrows them
//! (design `docs/design/settings`). A row is a setting's title, a muted line under it, and one
//! control at its end: a switch turns something on or off, a segmented control picks one of two, a
//! select one of three or more, a button runs an action, and muted text is a fact the user cannot
//! change.

#[cfg(test)]
mod tests;

use crate::state::State;
use rune::{El, Icon, Tx, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::icons::{LIBRARIES, ROBOT, SETTINGS, UPDATES, WRENCH};
use skillbinder_design::list_row::ListRow;
use skillbinder_design::tokens::text as style;

/// A section of Settings, in the order the page lists them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Section {
    General,
    Agents,
    Library,
    Updates,
    Troubleshooting,
}

impl Section {
    pub(super) const ALL: [Self; 5] = [
        Self::General,
        Self::Agents,
        Self::Library,
        Self::Updates,
        Self::Troubleshooting,
    ];

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Agents => "Agents",
            Self::Library => "Library & sync",
            Self::Updates => "Updates",
            Self::Troubleshooting => "Troubleshooting",
        }
    }

    pub(super) fn icon(self) -> &'static Icon {
        match self {
            Self::General => &SETTINGS,
            Self::Agents => &ROBOT,
            Self::Library => &LIBRARIES,
            Self::Updates => &UPDATES,
            Self::Troubleshooting => &WRENCH,
        }
    }

    /// What the keys of the section, its label, and its tab start with.
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::General => "settings-general",
            Self::Agents => "settings-agents",
            Self::Library => "settings-library",
            Self::Updates => "settings-updates",
            Self::Troubleshooting => "settings-troubleshooting",
        }
    }
}

/// One setting: its row, and what a search finds it by.
pub(super) struct SettingRow {
    row: ListRow,
    /// Its title, its line, and words it shows nowhere.
    searched: Vec<String>,
}

impl SettingRow {
    pub(super) fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        let title = title.into();
        Self {
            row: ListRow::new(key, title.as_str()),
            searched: vec![title],
        }
    }

    /// The muted line under the title.
    pub(super) fn detail(mut self, detail: impl Into<String>) -> Self {
        let detail = detail.into();
        self.searched.push(detail.clone());
        self.with(|row| row.detail(detail))
    }

    /// The line under the title drawn as `line`, such as a path in monospace, which reads
    /// `detail` for the search.
    pub(super) fn line(mut self, detail: impl Into<String>, line: El) -> Self {
        self.searched.push(detail.into());
        self.with(|row| row.line(line))
    }

    pub(super) fn keywords(mut self, keywords: &[&str]) -> Self {
        let keywords = keywords.iter().map(|keyword| (*keyword).to_owned());
        self.searched.extend(keywords);
        self
    }

    pub(super) fn leading(self, leading: El) -> Self {
        self.with(|row| row.leading(leading))
    }

    /// What sits under the title and its line, such as a command to copy.
    pub(super) fn under(self, under: impl IntoIterator<Item = El>) -> Self {
        self.with(|row| row.under(under))
    }

    pub(super) fn control(self, control: El) -> Self {
        self.with(|row| row.trailing(control))
    }

    /// Ends the row with `value`, a fact keyed `key` the user can't change.
    pub(super) fn fact(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.with(|row| row.fact(key, value))
    }

    fn with(self, draw: impl FnOnce(ListRow) -> ListRow) -> Self {
        Self {
            row: draw(self.row),
            ..self
        }
    }

    pub(super) fn build(self, k: &Kit) -> El {
        self.row.build(k)
    }
}

/// Rows under an optional title and description, in one card. `empty` shows in the card while the
/// group has no row and nothing is searched.
#[derive(Default)]
pub(super) struct Group {
    pub(super) title: Option<&'static str>,
    pub(super) description: Option<String>,
    pub(super) rows: Vec<SettingRow>,
    pub(super) empty: Option<El>,
}

impl Group {
    pub(super) fn new(rows: Vec<SettingRow>) -> Self {
        Self {
            rows,
            ..Self::default()
        }
    }

    pub(super) fn titled(title: &'static str, rows: Vec<SettingRow>) -> Self {
        Self {
            title: Some(title),
            ..Self::new(rows)
        }
    }
}

/// Keeps the rows of `groups` that `query` finds, ignoring case: in their title, their line, or
/// their keywords, or every row of a group or section whose title holds it. Groups left without a
/// row go, and so does what an empty group shows: a search lists only settings.
pub(super) fn search(section: Section, groups: Vec<Group>, query: &str) -> Vec<Group> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return groups;
    }
    let found = |text: &str| text.to_lowercase().contains(&query);
    let whole_section = found(section.title());
    let kept = |mut group: Group| {
        let whole = whole_section || group.title.is_some_and(found);
        let hit = |row: &SettingRow| whole || row.searched.iter().any(|text| found(text));
        group.rows.retain(hit);
        group.empty = None;
        (!group.rows.is_empty()).then_some(group)
    };
    groups.into_iter().filter_map(kept).collect()
}

/// A muted line keyed `key`, such as a group's description or a second line under a row's own.
pub(super) fn caption(key: impl Into<String>, line: impl Into<String>, k: &Kit) -> El {
    text(line.into())
        .key(key.into())
        .font(style::CAPTION)
        .color(k.c.text_muted)
        .wrap()
}

/// A row's small button keyed `key`, which does nothing while `inactive`.
pub(super) fn button(
    label: &str,
    key: impl Into<String>,
    variant: ButtonVariant,
    inactive: bool,
    press: impl Fn(&mut State, &mut Tx) + 'static,
    k: &Kit,
) -> El {
    Button::new(label)
        .variant(variant)
        .control_size(ControlSize::Small)
        .aria_disabled(inactive)
        .on_press(press)
        .build(k)
        .key(key.into())
}
