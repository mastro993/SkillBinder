//! Library's list (ADR 0042): each skill's row or tile ends in its place trigger, among the
//! plugins' read-only skills on All skills (ADR 0041), or why the list shows none: an empty
//! library or folder, or "No skills match" with Clear filters. Notes above it say which plugin
//! agents can't be read, when the active preset holds no skill, and how the last Update all went.

use super::{clear_filters, reveal};
use crate::dialogs::import_skills;
use crate::pages::plugins;
use crate::place_popover;
use crate::skill_list::item::{self, Item, folder_name};
use crate::skill_list::{self, Fit, plugin_item, skill_menu, unsettled};
use crate::snapshot_query::{LibraryEntry, Places, plugin_entries, plugins_sharing};
use crate::state::State;
use rune::{El, row};
use rune_kit::Kit;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::icons::{FOLDER, FOLDER_SEARCH};
use skillbinder_design::tokens::space;
use skillbinder_proto::{
    FolderId, LibrarySnapshot, LibraryView, Plugin, Preset, PresetId, Skill, SkillId,
};
use std::collections::BTreeMap;

/// What the list shows, worked out once per frame.
pub(super) struct Listing<'a> {
    pub s: &'a State,
    /// The skill whose place popover is open.
    pub popover: Option<&'a SkillId>,
    pub library: &'a LibrarySnapshot,
    pub places: &'a Places<'a>,
    pub active: Option<&'a Preset>,
    pub tab: Option<&'a FolderId>,
    pub fit: Fit,
    /// The search or a filter narrows the list.
    pub narrowed: bool,
}

/// The plugins shipping each library skill's slug too: every plugin skill Library lists with
/// nothing narrowing it, so a folder tab, the search, and the filters keep the mark (L2).
fn sharing<'a>(listing: &Listing<'a>) -> BTreeMap<&'a SkillId, Vec<&'a Plugin>> {
    let snapshot = &listing.s.snapshot;
    plugins_sharing(snapshot, plugin_entries(snapshot))
}

impl Listing<'_> {
    fn active_id(&self) -> &PresetId {
        self.active
            .map_or(&self.library.library.active_preset, |preset| &preset.id)
    }
}

/// The notes above the list: on All skills each plugin agent whose records can't be read, then
/// the active preset holds no skill, and the last Update all's outcome until the page changes.
pub(super) fn notes(listing: &Listing, k: &Kit) -> Vec<El> {
    let snapshot = &listing.s.snapshot;
    let unread = snapshot
        .plugins
        .errors
        .iter()
        .filter(|_| listing.tab.is_none());
    let unread = unread.map(|(agent, error)| plugins::read_error(*agent, error, k));
    let skills = &listing.library.library.skills;
    let empty = listing.active.filter(|preset| {
        !skills.is_empty()
            && !skills
                .iter()
                .any(|skill| skill.presets.contains_key(&preset.id))
    });
    let none_active = empty.map(|preset| {
        let line = format!("No skills active in {}", preset.name);
        skill_list::note("library-none-active", line, k)
    });
    let outcome = skill_list::update_outcome(listing.s, k);
    unread.chain(none_active).chain(outcome).collect()
}

pub(super) fn view(
    listing: &Listing,
    entries: &[LibraryEntry],
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    if entries.is_empty() {
        return nothing(listing, k);
    }
    let sharing = sharing(listing);
    let items = entries.iter().map(|entry| match entry {
        LibraryEntry::Skill(skill) => {
            let plugins = sharing.get(&skill.id).map_or(&[][..], Vec::as_slice);
            item(listing, skill, plugins, k, layer)
        }
        LibraryEntry::Plugin(entry) => plugin_item::view(entry, listing.fit.layout, k),
    });
    skill_list::frame(listing.fit.layout, items.collect(), k)
}

/// Why the list is empty: what narrows it matches nothing, or there is nothing to narrow.
fn nothing(listing: &Listing, k: &Kit) -> El {
    if listing.narrowed {
        return skill_list::no_match(clear_filters, k);
    }
    let empty = match folder_name(listing.library, listing.tab) {
        Some(folder) => {
            let title = format!("No skills in {folder}");
            EmptyState::icon("library-empty", &FOLDER, title)
        }
        None => EmptyState::icon(
            "library-empty",
            &FOLDER_SEARCH,
            "No skills in your library yet",
        )
        .action(import_skills::scan_action(listing.s, k)),
    };
    empty.build(k)
}

/// A skill's row or tile, its text faded while it is on nowhere, marked "Also in <plugin>" when
/// `plugins` ship its slug too.
fn item(listing: &Listing, skill: &Skill, plugins: &[&Plugin], k: &Kit, layer: &mut Vec<El>) -> El {
    let (s, fit) = (listing.s, listing.fit);
    let places = listing.places.of(skill, listing.active_id());
    let open = listing.popover == Some(&skill.id);
    let trigger_fit = place_popover::Fit {
        narrow: fit.narrow,
        grid: fit.layout == LibraryView::Grid,
    };
    let trigger = place_popover::trigger(s, &places, open, trigger_fit, k, layer);
    let end = row()
        .gap(space::SM)
        .items_center()
        .shrink()
        .min_w(0.0)
        .children(unsettled(s, &skill.id, k))
        .child(trigger);
    let folder = folder_name(listing.library, skill.folder_id.as_ref())
        .filter(|_| listing.tab.is_none() && fit.tags);
    let faded = !places.is_active();
    let shown = Item {
        skill,
        faded,
        marks: plugin_item::also_in(&skill.id, plugins, faded, k)
            .into_iter()
            .collect(),
        described: plugin_item::also_in_line(plugins),
        folder,
        end,
    };
    let marked = reveal::flashing(s, &skill.id, k);
    let drawn = item::view(s, shown, fit, k).children(marked);
    skill_menu::wrap(s, skill, listing.active, fit.layout, drawn, k, layer)
}
