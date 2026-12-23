//! Library's list (ADR 0042): a row or a grid tile per skill, each opening the skill's page and
//! ending in its place trigger, or why it shows none: an empty library or folder, or "No skills
//! match" with Clear filters. Notes above it say when the active preset holds no skill and how
//! the last Update all went.

use super::marks::{marks, unsettled};
use super::{LibraryPage, page, skill_menu};
use crate::dialogs::import_skills;
use crate::place_popover;
use crate::skill_updates::summary;
use crate::snapshot_query::{LibraryFilter, Places};
use crate::state::{Route, State};
use rune::{Cursor, El, TextEdit, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, ListRow};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::empty_state::empty_state;
use skillbinder_design::icons::{FOLDER, FOLDER_SEARCH, SEARCH};
use skillbinder_design::library::{DIVIDER_INSET, GRID_GAP, GRID_MIN, NARROW_LIST, NARROW_TILE};
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{opacity, radius, space, text as style};
use skillbinder_proto::{FolderId, LibrarySnapshot, LibraryView, Preset, Skill, SkillId};

/// What the list shows, worked out once per frame.
pub(super) struct Listing<'a> {
    pub s: &'a State,
    pub shown: &'a LibraryPage,
    /// The skill whose place popover is open.
    pub popover: Option<&'a SkillId>,
    pub library: &'a LibrarySnapshot,
    pub places: &'a Places<'a>,
    pub active: Option<&'a Preset>,
    pub tab: Option<&'a FolderId>,
    /// A row or tile is too narrow for workspace names: a list narrower than [`NARROW_LIST`], or
    /// a tile narrower than [`NARROW_TILE`].
    pub narrow: bool,
    /// A row has room for its folder tag: in Grid, or in a list at least [`NARROW_LIST`] wide.
    pub tags: bool,
    pub layout: LibraryView,
}

impl Listing<'_> {
    /// The key of `skill`'s row or tile.
    pub(super) fn key(&self, skill: &SkillId) -> String {
        match self.layout {
            LibraryView::List => format!("skill-row-{skill}"),
            LibraryView::Grid => format!("skill-card-{skill}"),
        }
    }

    /// How narrow rows or tiles are, and whether tags fit, on a page `width` points wide.
    pub(super) fn fit(layout: LibraryView, width: f32) -> (bool, bool) {
        match layout {
            LibraryView::List => (width < NARROW_LIST, width >= NARROW_LIST),
            LibraryView::Grid => (tile_width(width) < NARROW_TILE, true),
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

/// The notes above the list: the active preset holds no skill, and the last Update all's
/// outcome until the page changes.
pub(super) fn notes(listing: &Listing, k: &Kit) -> Vec<El> {
    let note = |key: &str, line: String| {
        text(line)
            .key(key.to_owned())
            .font(style::BODY_MD)
            .color(k.c.text_muted)
    };
    let skills = &listing.library.library.skills;
    let empty = listing.active.filter(|preset| {
        !skills.is_empty()
            && !skills
                .iter()
                .any(|skill| skill.presets.contains_key(&preset.id))
    });
    let none_active = empty.map(|preset| {
        note(
            "library-none-active",
            format!("No skills active in {}", preset.name),
        )
    });
    let window = listing.s.window.as_ref();
    let outcome = window.and_then(|window| window.update_outcome.as_ref());
    let outcome = outcome.map(|outcome| note("library-update-outcome", summary(outcome)));
    none_active.into_iter().chain(outcome).collect()
}

pub(super) fn view(listing: &Listing, skills: &[&Skill], k: &Kit, layer: &mut Vec<El>) -> El {
    if skills.is_empty() {
        return nothing(listing, k);
    }
    let items = skills.iter().map(|skill| item(listing, skill, k, layer));
    match listing.layout {
        LibraryView::List => card(items, k),
        LibraryView::Grid => col()
            .key("skill-grid")
            .w_full()
            .auto_fill_columns(GRID_MIN)
            .gap(GRID_GAP)
            .children(items),
    }
}

/// The rows in one flat card, divided by hairlines inset from its edges.
fn card(rows: impl Iterator<Item = El>, k: &Kit) -> El {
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
    for (index, drawn) in rows.enumerate() {
        if index > 0 {
            card = card.child(hairline());
        }
        card = card.child(drawn);
    }
    card
}

/// Why the list is empty: what narrows it matches nothing, or there is nothing to narrow.
fn nothing(listing: &Listing, k: &Kit) -> El {
    let shown = listing.shown;
    if shown.filter.narrows() || !shown.search.text.trim().is_empty() {
        let clear = Button::new("Clear filters")
            .variant(ButtonVariant::Neutral)
            .control_size(ControlSize::Small)
            .on_press(clear_filters)
            .build(k)
            .key("skill-list-clear-filters");
        return empty_state(
            "skill-list-no-match",
            &SEARCH,
            "No skills match",
            Some(clear),
            k,
        );
    }
    let folder = listing.tab.and_then(|id| {
        let folders = &listing.library.library.folders;
        folders.iter().find(|folder| &folder.id == id)
    });
    match folder {
        Some(folder) => empty_state(
            "library-empty",
            &FOLDER,
            format!("No skills in {}", folder.name),
            None,
            k,
        ),
        None => empty_state(
            "library-empty",
            &FOLDER_SEARCH,
            "No skills in your library yet",
            Some(import_skills::scan_action(listing.s, k)),
            k,
        ),
    }
}

/// Clears the search and the filters, keeping the folder tab.
fn clear_filters(s: &mut State) {
    if let Some(page) = page(s) {
        page.filter = LibraryFilter::default();
        page.search = TextEdit::default();
    }
}

/// A skill's row or tile, inside its menu.
fn item(listing: &Listing, skill: &Skill, k: &Kit, layer: &mut Vec<El>) -> El {
    let s = listing.s;
    let active_id = listing.active.map(|preset| &preset.id);
    let fallback = &listing.library.library.active_preset;
    let places = listing.places.of(skill, active_id.unwrap_or(fallback));
    let faded = !places.is_active();
    let description = listing
        .library
        .details
        .get(&skill.id)
        .map_or("", |details| details.description.as_str());
    let open = listing.popover == Some(&skill.id);
    let fit = place_popover::Fit {
        narrow: listing.narrow,
        grid: listing.layout == LibraryView::Grid,
    };
    let trigger = place_popover::trigger(s, &places, open, fit, k, layer);
    let end = row()
        .gap(space::SM)
        .items_center()
        .shrink()
        .min_w(0.0)
        .children(unsettled(s, &skill.id, k))
        .child(trigger);
    let title = title(listing, skill, faded, k);
    let id = skill.id.clone();
    let open_skill = move |s: &mut State| s.navigate(|nav| nav.go(Route::Skill(id.clone())));
    let drawn = match listing.layout {
        LibraryView::List => {
            let description = text(description.to_owned())
                .key(format!("desc-{}", skill.id))
                .font(style::CAPTION)
                .color(k.c.text_muted)
                .truncate()
                .min_w(0.0)
                .opacity(if faded { opacity::INACTIVE } else { 1.0 });
            let lines = col()
                .min_w(0.0)
                .gap(space::XXS)
                .child(title)
                .child(description);
            ListRow::new(skill.id.as_str())
                .key(listing.key(&skill.id))
                .title_with(move |_, _| lines)
                .trailing(end)
                .on_press(open_skill)
                .build(k)
        }
        LibraryView::Grid => skill_card(title, description, end, faded, k)
            .key(listing.key(&skill.id))
            .role("button")
            .label(skill.id.as_str())
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_fill(k.c.hover)
            .hover_group_shared(place_popover::tile_group(&skill.id))
            .on_press(open_skill),
    };
    skill_menu::wrap(listing, skill, drawn, k, layer)
}

/// The slug, its marks, and under All skills, where it fits, its folder; the slug and folder
/// fade while the skill is inactive.
fn title(listing: &Listing, skill: &Skill, faded: bool, k: &Kit) -> El {
    let fade = if faded { opacity::INACTIVE } else { 1.0 };
    let slug = text(skill.id.to_string())
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .truncate()
        .min_w(0.0)
        .opacity(fade);
    let folder = skill.folder_id.as_ref().and_then(|id| {
        let folders = &listing.library.library.folders;
        folders.iter().find(|folder| &folder.id == id)
    });
    let tag = folder
        .filter(|_| listing.tab.is_none() && listing.tags)
        .map(|folder| {
            let name = ChipTone::Neutral.label(folder.name.as_str(), k).key("tag");
            chip(ChipTone::Neutral, [name], k).opacity(fade)
        });
    row()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(slug)
        .children(marks(listing.s, skill, k))
        .children(tag)
}
