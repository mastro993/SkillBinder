//! The skill list every page that lists skills shares (ADR 0042): one search and one layout for
//! every page, a toolbar that stays put over the list, and a row in one card or a grid tile per
//! skill. A page says which filters its toolbar has, what each row marks and ends in, and what
//! it shows with nothing to list.

pub(crate) mod item;
mod marks;
pub(crate) mod opener;
pub(crate) mod plugin_item;
pub(crate) mod skill_menu;
pub(crate) mod toolbar;

pub(crate) use marks::{unsettled, update_mark, validation};

use crate::skill_updates::summary;
use crate::state::State;
use rune::{Cx, El, TextEdit, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::icons::SEARCH;
use skillbinder_design::library::{
    DIVIDER_INSET, FOLD_SEGMENTS, GRID_GAP, GRID_MIN, NARROW_LIST, NARROW_TILE,
};
use skillbinder_design::page;
use skillbinder_design::tokens::{radius, text as style};
use skillbinder_proto::{AppSnapshot, LibraryView};

/// The search and the layout, which every page that lists skills shares for the session.
#[derive(Default)]
pub(crate) struct SkillList {
    pub(crate) search: TextEdit,
    /// The layout just picked, until the saved preference holds it.
    pub(crate) picked: Option<LibraryView>,
}

impl SkillList {
    /// Follows `snapshot`: a picked layout the preference holds stops standing in for it.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        if self.picked == Some(snapshot.preferences.library_view) {
            self.picked = None;
        }
    }

    /// The search, lowercase and trimmed.
    pub(crate) fn query(&self) -> String {
        self.search.text.trim().to_lowercase()
    }
}

/// The list's part of the window.
fn list(s: &mut State) -> Option<&mut SkillList> {
    s.window.as_mut().map(|window| &mut window.pages.list)
}

/// Clears the search.
pub(crate) fn clear_search(s: &mut State) {
    if let Some(list) = list(s) {
        list.search = TextEdit::default();
    }
}

/// How a list fits the page it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    pub(crate) layout: LibraryView,
    /// A row or tile is too narrow for workspace names: a list narrower than [`NARROW_LIST`], or
    /// a tile narrower than [`NARROW_TILE`].
    pub(crate) narrow: bool,
    /// A row has room for its folder tag: in Grid, or in a list at least [`NARROW_LIST`] wide.
    pub(crate) tags: bool,
    /// The toolbar is too narrow for its segments, which fold into one menu.
    pub(crate) folded: bool,
}

impl Fit {
    /// How `shown` fits the page whose column is keyed `column`.
    pub(crate) fn of(s: &State, shown: &SkillList, column: &str, cx: &Cx<State>) -> Self {
        let layout = shown.picked.unwrap_or(s.snapshot.preferences.library_view);
        let width = cx.layout_size(column);
        Self::on(layout, width.map_or(page::COLUMN, |[width, _]| width))
    }

    /// How a list in `layout` fits a page `width` points wide.
    pub(crate) fn on(layout: LibraryView, width: f32) -> Self {
        let (narrow, tags) = match layout {
            LibraryView::List => (width < NARROW_LIST, width >= NARROW_LIST),
            LibraryView::Grid => (tile_width(width) < NARROW_TILE, true),
        };
        Self {
            layout,
            narrow,
            tags,
            folded: width < FOLD_SEGMENTS,
        }
    }
}

/// How wide each tile is in a grid `width` points wide, with as many columns of at least
/// [`GRID_MIN`] as fit.
fn tile_width(width: f32) -> f32 {
    let columns = ((width + GRID_GAP) / (GRID_MIN + GRID_GAP))
        .floor()
        .max(1.0);
    (width - (columns - 1.0) * GRID_GAP) / columns
}

/// `items` in `layout`: rows in one flat card, divided by hairlines inset from its edges, or
/// tiles in a grid.
pub(crate) fn frame(layout: LibraryView, items: Vec<El>, k: &Kit) -> El {
    match layout {
        LibraryView::List => card(items, k),
        LibraryView::Grid => col()
            .key("skill-grid")
            .w_full()
            .auto_fill_columns(GRID_MIN)
            .gap(GRID_GAP)
            .children(items),
    }
}

fn card(rows: Vec<El>, k: &Kit) -> El {
    let hairline = || {
        row()
            .w_full()
            .px(DIVIDER_INSET)
            .child(el().h(1.0).grow(1.0).fill(k.c.border_base))
    };
    let mut card = col()
        .key("skill-list")
        .w_full()
        .radius(radius::LG)
        .clip_rounded(radius::LG)
        .fill(k.c.page)
        .border(1.0, k.c.border_base);
    for (index, drawn) in rows.into_iter().enumerate() {
        if index > 0 {
            card = card.child(hairline());
        }
        card = card.child(drawn);
    }
    card
}

/// A muted line over the list, keyed `key`.
pub(crate) fn note(key: &str, line: String, k: &Kit) -> El {
    text(line)
        .key(key.to_owned())
        .font(style::BODY_MD)
        .color(k.c.text_muted)
}

/// The last Update all's outcome, until the page changes.
pub(crate) fn update_outcome(s: &State, k: &Kit) -> Option<El> {
    let outcome = s.window.as_ref()?.update_outcome.as_ref()?;
    Some(note("library-update-outcome", summary(outcome), k))
}

/// "No skills match" with Clear filters, which runs `clear`: what narrows the list keeps nothing.
pub(crate) fn no_match(clear: fn(&mut State), k: &Kit) -> El {
    let clear = Button::new("Clear filters")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(clear)
        .build(k)
        .key("skill-list-clear-filters");
    EmptyState::icon("skill-list-no-match", &SEARCH, "No skills match")
        .action(clear)
        .build(k)
}

#[cfg(test)]
mod tests {
    use super::Fit;
    use skillbinder_proto::LibraryView::{Grid, List};

    #[test]
    fn a_tile_narrows_by_its_own_width_and_keeps_its_folder_tag() {
        let fit = |layout, width| {
            let fit = Fit::on(layout, width);
            (fit.narrow, fit.tags)
        };
        assert_eq!(fit(List, 300.0), (true, false));
        assert_eq!(fit(Grid, 300.0), (false, true), "one 300-point tile");
        assert_eq!(fit(Grid, 380.0), (true, true), "two 184-point tiles");
        assert_eq!(fit(List, 600.0), (false, true));
    }
}
