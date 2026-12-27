//! The one seam for saving preferences: each save edits the preferences the window last asked
//! for, so two saves in a row keep both changes. Each write joins the engine's queue before
//! `save` returns, so writes land in the order they were asked for, and quitting right after one
//! still stores it. A refused save shows in the error notice.

use crate::state::State;
use skillbinder_proto::{AppResult, Preferences};

/// The preferences asked for and not yet saved.
#[derive(Default)]
pub(crate) struct Writes {
    /// The newest preferences asked for, until their save lands.
    wanted: Option<(u64, Preferences)>,
    asked: u64,
}

/// The preferences as last asked for, or the stored ones, so a choice shows before its save lands
/// and goes back if the save is refused.
pub(crate) fn chosen(s: &State) -> &Preferences {
    let wanted = s.prefs.wanted.as_ref();
    wanted.map_or(&s.snapshot.preferences, |(_, wanted)| wanted)
}

/// Saves the preferences [`chosen`] last, as `edit` changes them. `refused` runs if the save is
/// refused.
pub(crate) fn save(
    s: &mut State,
    edit: impl FnOnce(&mut Preferences),
    refused: impl FnOnce(&mut State) + Send + 'static,
) {
    let mut next = chosen(s).clone();
    edit(&mut next);
    let writes = &mut s.prefs;
    writes.asked += 1;
    let asked = writes.asked;
    writes.wanted = Some((asked, next.clone()));
    let app = s.svc.app.clone();
    // Queued here, not in the task: spawned tasks may start in any order.
    let saving = s.svc.client.save_preferences(next);
    s.svc.client.runtime().spawn(async move {
        let result = saving.await;
        app.update(move |s, _| landed(s, asked, result, refused));
    });
}

fn landed(s: &mut State, asked: u64, result: AppResult<()>, refused: impl FnOnce(&mut State)) {
    if s.prefs.wanted.as_ref().is_some_and(|(id, _)| *id == asked) {
        s.prefs.wanted = None;
    }
    if let Err(error) = result {
        s.show_error(error);
        refused(s);
    }
}
