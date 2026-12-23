//! Library's list (ADR 0042): each skill's row or tile ends in its place trigger, or why the
//! list shows none: an empty library or folder, or "No skills match" with Clear filters. Notes
//! above it say when the active preset holds no skill and how the last Update all went.

use super::clear_filters;
use crate::dialogs::import_skills;
use crate::place_popover;
use crate::skill_list::item::{self, Item};
use crate::skill_list::{self, Fit, unsettled};
use crate::skill_updates::summary;
use crate::snapshot_query::Places;
use crate::state::State;
use rune::{El, row, text};
use rune_kit::Kit;
use skillbinder_design::empty_state::empty_state;
use skillbinder_design::icons::{FOLDER, FOLDER_SEARCH};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{
    Folder, FolderId, LibrarySnapshot, LibraryView, Preset, PresetId, Skill, SkillId,
};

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

impl<'a> Listing<'a> {
    fn folder(&self, id: Option<&FolderId>) -> Option<&'a Folder> {
        let folders = &self.library.library.folders;
        folders.iter().find(|folder| Some(&folder.id) == id)
    }

    fn active_id(&self) -> &PresetId {
        self.active
            .map_or(&self.library.library.active_preset, |preset| &preset.id)
    }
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
    skill_list::frame(listing.fit.layout, items.collect(), k)
}

/// Why the list is empty: what narrows it matches nothing, or there is nothing to narrow.
fn nothing(listing: &Listing, k: &Kit) -> El {
    if listing.narrowed {
        return skill_list::no_match(clear_filters, k);
    }
    match listing.folder(listing.tab) {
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

/// A skill's row or tile, its text faded while it is on nowhere.
fn item(listing: &Listing, skill: &Skill, k: &Kit, layer: &mut Vec<El>) -> El {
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
    let folder = listing
        .folder(skill.folder_id.as_ref())
        .filter(|_| listing.tab.is_none() && fit.tags);
    let shown = Item {
        skill,
        faded: !places.is_active(),
        folder: folder.map(|folder| folder.name.as_str()),
        end,
    };
    item::view(s, shown, fit, k, layer)
}
