//! Show in Library: Library on All skills with its search and filters cleared, scrolled to one
//! skill, whose row or tile flashes once, without opening the skill's page.

use super::{LibraryTab, clear_filters, page};
use crate::flash::Flash;
use crate::shell::page_key;
use crate::skill_list::item;
use crate::state::{Route, State};
use rune::{El, Tx};
use rune_kit::Kit;
use skillbinder_design::flash::flash;
use skillbinder_proto::SkillId;

/// Opens Library on every skill, unfiltered, with `skill` at its top, or as near as it scrolls,
/// and returns whether it did: the progress strip and a dialog whose operation runs hold the page.
pub(crate) fn reveal(s: &mut State, skill: &SkillId, tx: &mut Tx) -> bool {
    s.navigate(|nav| nav.go(Route::Library));
    let window = s.window.as_ref();
    if window.is_none_or(|window| window.nav.route() != &Route::Library) {
        return false;
    }
    clear_filters(s);
    let Some(page) = page(s) else {
        return false;
    };
    page.tab = LibraryTab::All;
    page.flash = Some(Flash::after(page.flash.as_ref(), Some(skill.to_string())));
    let picked = s.window.as_ref().and_then(|w| w.pages.list.picked);
    let layout = picked.unwrap_or(s.snapshot.preferences.library_view);
    let row = item::key(layout, skill);
    tx.scroll_key_to(format!("{}/{row}", page_key(&Route::Library)), 0.0);
    true
}

/// The flash over `skill`'s row or tile, while it is the one marked.
pub(super) fn flashing(s: &State, skill: &SkillId, k: &Kit) -> Option<El> {
    let page = &s.window.as_ref()?.pages.library;
    let on = page.flash.as_ref()?.on(Some(skill.as_str()))?;
    Some(flash(on, k))
}
