//! Ignoring a found skill from a place's page (ADR 0033, 0036). An ignore names a slug
//! everywhere and is saved at once, as the window's short work, with no toast: Stop ignoring is
//! its undo, and the row it brings back flashes once. Both are refused while anything blocks or
//! Sync runs.

use super::page;
use crate::flash::Flash;
use crate::short_work;
use crate::state::State;
use rune::El;
use rune_kit::Kit;
use skillbinder_design::flash::flash;
use skillbinder_proto::AppResult;

/// Ignores the found skills `slugs`.
pub(super) fn ignore(s: &mut State, slugs: Vec<String>) {
    save(s, slugs, true, |_, _| {});
}

/// Stops ignoring the found skill `slug`, `key`.
pub(super) fn stop(s: &mut State, slug: String, key: String) {
    save(s, vec![slug], false, |s, result| stopped(s, result, key));
}

/// Flashes the row `key` once Stop ignoring brought it back.
pub(super) fn stopped(s: &mut State, result: &AppResult<()>, key: String) {
    if let (Ok(()), Some(page)) = (result, page(s)) {
        page.flash = Some(Flash::after(page.flash.as_ref(), Some(key)));
    }
}

fn save(
    s: &mut State,
    slugs: Vec<String>,
    ignored: bool,
    saved: impl FnOnce(&mut State, &AppResult<()>) + Send + 'static,
) {
    if s.gate.blocked_or_syncing(&s.snapshot) {
        return;
    }
    let client = s.svc.client.clone();
    let saving = async move { client.set_ignored(slugs, ignored).await };
    short_work::run(s, saving, saved);
}

/// The flash over the row `key`, while it is the one that flashes.
pub(super) fn flashing(s: &State, key: &str, k: &Kit) -> Option<El> {
    let window = s.window.as_ref()?;
    let on = window.pages.place.flash.as_ref()?.on(Some(key))?;
    Some(flash(on, k))
}
