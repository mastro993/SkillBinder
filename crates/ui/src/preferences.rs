//! The one seam for saving preferences: each save edits the preferences the window last asked
//! for, so two saves in a row keep both changes. A write that starts after a newer one is
//! dropped, so an older write never overwrites a newer one. A refused save shows in the error
//! notice.

use crate::state::State;
use skillbinder_proto::{AppResult, Preferences};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// The preferences asked for and not yet saved, and the newest write started.
#[derive(Default)]
pub(crate) struct Writes {
    /// The newest preferences asked for, until their save lands.
    wanted: Option<(u64, Preferences)>,
    asked: u64,
    started: Arc<AtomicU64>,
}

/// Saves the preferences asked for last, or the stored ones, as `edit` changes them. `refused`
/// runs if the save is refused.
pub(crate) fn save(
    s: &mut State,
    edit: impl FnOnce(&mut Preferences),
    refused: impl FnOnce(&mut State) + Send + 'static,
) {
    let writes = &mut s.prefs;
    let mut next = writes.wanted.as_ref().map_or_else(
        || s.snapshot.preferences.clone(),
        |(_, wanted)| wanted.clone(),
    );
    edit(&mut next);
    writes.asked += 1;
    let asked = writes.asked;
    writes.wanted = Some((asked, next.clone()));
    let started = Arc::clone(&writes.started);
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        if started.fetch_max(asked, Ordering::SeqCst) > asked {
            return;
        }
        let result = client.save_preferences(next).await;
        app.update(move |s, _| landed(s, asked, result, refused));
    });
}

fn landed(s: &mut State, asked: u64, result: AppResult<()>, refused: impl FnOnce(&mut State)) {
    if s.prefs.wanted.as_ref().is_some_and(|(id, _)| *id == asked) {
        s.prefs.wanted = None;
    }
    if let Err(error) = result {
        if let Some(window) = &mut s.window {
            window.error = Some(error);
        }
        refused(s);
    }
}
