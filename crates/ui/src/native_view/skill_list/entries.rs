//! A skill list's entries in the view chosen for every page: one card of rows, which starts with
//! the nothing-on line while a place page has nothing on there, or a grid of tiles. Library skills
//! draw as Library rows and tiles ending in the profile's [`RowEnd`], and found skills as found
//! rows and tiles.

use super::super::NativeView;
use super::super::agent_page::agent_page_row;
use super::super::library_copies::{AgentRow, Placement, placements};
use super::super::library_items::{ITEM_GROUP, RowEnd, SkillItem, row_frame};
use super::super::skill_picker::Place;
use super::super::snapshot_query::{
    Entry, ListEntry, ListModel, Places, has_update, page_plugin_skills, plugins_sharing,
};
use super::super::workspace_targets::folders;
use super::ListProfile;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, prelude::FluentBuilder,
    px,
};
use skillbinder_design::library::{GRID_GAP, GRID_MIN, NARROW_LIST, NARROW_TILE};
use skillbinder_design::tokens::text;
use skillbinder_design::{Level, Surface, Text};
use skillbinder_proto::{
    LibrarySnapshot, LibraryView, ManagedCopy, Plugin, PresetId, Skill, SkillId, Workspace,
};
use std::collections::BTreeMap;

impl NativeView {
    /// `model`'s entries as `profile`'s page lists them, in the chosen view.
    pub(super) fn list_entries(
        &self,
        profile: &ListProfile<'_>,
        model: &ListModel<'_>,
        places: &Places<'_>,
        active: Option<&PresetId>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(library) = &self.snapshot.library else {
            return div().into_any_element();
        };
        let width = self.content_width(window);
        let grid = self.library_view == LibraryView::Grid;
        let columns = grid_columns(width);
        let narrow = if grid {
            tile_width(width, columns) < NARROW_TILE
        } else {
            width < NARROW_LIST
        };
        let items = Items {
            ends: Ends::new(self, profile, places, active),
            library,
            // The review glyph counts the copies that need review in every scope.
            placed: placements(&library.copies, &[]),
            // A row marks the plugins whose skill of its slug the page lists too (L2).
            sharing: plugins_sharing(&self.snapshot, page_plugin_skills(&self.snapshot, profile)),
            // A narrow list has no room for folder tags.
            tags: grid || width >= NARROW_LIST,
        };
        if grid {
            self.entries_grid(profile, model, &items, columns, narrow, cx)
        } else {
            self.entries_card(profile, model, &items, narrow, cx)
        }
    }

    /// A grid of tiles, `columns` wide, in the list's order.
    fn entries_grid(
        &self,
        profile: &ListProfile<'_>,
        model: &ListModel<'_>,
        items: &Items<'_>,
        columns: u16,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let workspace = profile.workspace();
        let tiles: Vec<AnyElement> = model
            .entries
            .iter()
            .filter_map(|entry| match entry {
                ListEntry::Library(skill) => items
                    .item(self, skill)
                    .map(|item| self.skill_card(&item, narrow, cx)),
                ListEntry::Plugin(entry) => Some(self.plugin_skill_tile(entry, cx)),
                ListEntry::Found(row) => Some(self.found_tile(workspace, row, cx)),
            })
            .collect();
        let reveal = self.reveal(model.entries.iter().map(ListEntry::skill), cx);
        div()
            .grid()
            .grid_cols(columns)
            .gap(px(GRID_GAP))
            .children(tiles)
            .when_some(reveal, |grid, reveal| grid.on_children_prepainted(reveal))
            .into_any_element()
    }

    /// One card of rows, by slug, starting with the nothing-on line while a place page has nothing
    /// on there and nothing narrows its list.
    fn entries_card(
        &self,
        profile: &ListProfile<'_>,
        model: &ListModel<'_>,
        items: &Items<'_>,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let nothing_on = profile.nothing_on().filter(|_| model.nothing_on());
        let first = usize::from(nothing_on.is_some());
        let last = (first + model.entries.len()).saturating_sub(1);
        let workspace = profile.workspace();
        let rows: Vec<AnyElement> = model
            .entries
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| {
                let index = first + at;
                match entry {
                    ListEntry::Library(skill) => items
                        .item(self, skill)
                        .map(|item| self.skill_row(&item, index, index == last, narrow, cx)),
                    ListEntry::Plugin(entry) => {
                        Some(self.plugin_skill_row(entry, index, index == last, cx))
                    }
                    ListEntry::Found(row) => {
                        Some(self.found_row(workspace, row, index, index == last, cx))
                    }
                }
            })
            .collect();
        let shown = nothing_on
            .iter()
            .map(|_| None)
            .chain(model.entries.iter().map(ListEntry::skill));
        let reveal = self.reveal(shown, cx);
        Surface::new(Level::Flat)
            .apply(v_flex(), cx.theme())
            .children(nothing_on.map(|line| {
                row_frame("page-nothing-on".to_owned(), ITEM_GROUP, 0, last == 0).child(
                    Text::labeled("nothing-on", line)
                        .level(text::BODY_SM)
                        .muted(),
                )
            }))
            .children(rows)
            .when_some(reveal, |list, reveal| list.on_children_prepainted(reveal))
            .into_any_element()
    }
}

/// What a page's rows and tiles of library skills share, computed once per render.
struct Items<'a> {
    ends: Ends<'a>,
    library: &'a LibrarySnapshot,
    placed: BTreeMap<SkillId, Placement>,
    /// The plugins shipping each library skill's slug too.
    sharing: BTreeMap<&'a SkillId, Vec<&'a Plugin>>,
    /// Rows show folder tags.
    tags: bool,
}

impl Items<'_> {
    /// `skill`'s row or tile; none on Library without an active preset, which lists nothing then.
    fn item<'b>(&'b self, view: &'b NativeView, skill: &'b Skill) -> Option<SkillItem<'b>> {
        let end = self.ends.of(view, skill, &self.library.copies)?;
        Some(SkillItem {
            skill,
            details: self.library.details.get(&skill.id),
            folder: view.folder_label(skill).filter(|_| self.tags),
            update: has_update(&view.snapshot, &skill.id),
            drifted: skill.drift.is_some(),
            placement: self.placed.get(&skill.id),
            plugins: self.sharing.get(&skill.id).map_or(&[], Vec::as_slice),
            end,
        })
    }
}

/// What every row of a page ends with, from what the page computes once.
enum Ends<'a> {
    /// Library: where the skill is on, through the active preset.
    Places {
        places: &'a Places<'a>,
        active: Option<&'a PresetId>,
    },
    /// A workspace's page, with the folders its directories resolve to.
    Workspace {
        workspace: &'a Workspace,
        folders: Vec<Entry>,
    },
    /// An agent's or Universal's page.
    Agents { place: &'a Place, row: &'a AgentRow },
}

impl<'a> Ends<'a> {
    fn new(
        view: &NativeView,
        profile: &'a ListProfile<'a>,
        places: &'a Places<'a>,
        active: Option<&'a PresetId>,
    ) -> Self {
        match profile {
            ListProfile::Library { .. } => Self::Places { places, active },
            ListProfile::Workspace(workspace) => Self::Workspace {
                workspace,
                folders: folders(&view.snapshot.agents, workspace, &view.snapshot.home),
            },
            ListProfile::Agents { place, row, .. } => Self::Agents { place, row },
        }
    }

    /// The end of `skill`'s row, given the library's `copies`; none on Library without an active
    /// preset.
    fn of<'b>(
        &'b self,
        view: &'b NativeView,
        skill: &'b Skill,
        copies: &'b [ManagedCopy],
    ) -> Option<RowEnd<'b>> {
        match self {
            Self::Places { places, active } => {
                active.map(|active| RowEnd::Places(places.of(skill, active)))
            }
            Self::Workspace { workspace, folders } => Some(RowEnd::Workspace(
                view.workspace_row(workspace, folders, skill, copies),
            )),
            Self::Agents { place, row } => {
                Some(RowEnd::Agent(agent_page_row(place, row, skill, copies)))
            }
        }
    }
}

/// As many columns of at least `GRID_MIN` as fit, at least one.
pub(in crate::native_view) fn grid_columns(width: f32) -> u16 {
    // Truncation is intended: only whole columns fit.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let columns = ((width + GRID_GAP) / (GRID_MIN + GRID_GAP)).floor().max(1.) as u16;
    columns
}

/// One tile's width in a grid of `columns`.
fn tile_width(width: f32, columns: u16) -> f32 {
    let columns = f32::from(columns);
    (width - (columns - 1.) * GRID_GAP) / columns
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_fits_whole_columns_and_keeps_one() {
        assert_eq!(grid_columns(100.), 1);
        assert_eq!(grid_columns(371.), 1);
        assert_eq!(grid_columns(372.), 2);
        assert_eq!(grid_columns(916.), 4);
        assert_eq!(tile_width(916., 4), 220.);
    }
}
