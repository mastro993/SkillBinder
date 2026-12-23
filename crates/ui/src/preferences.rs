//! The one seam for saving preferences: each save edits the preferences the window last asked
//! for, so two saves in a row keep both changes. Each write joins the engine's queue before
//! `save` returns, so writes land in the order they were asked for, and quitting right after one
//! still stores it. A refused save shows in the error notice.

use crate::state::State;
use skillbinder_proto::{AppResult, Preferences};
use std::future::Future;
use std::task::{Context, Poll, Waker};

/// The preferences asked for and not yet saved.
#[derive(Default)]
pub(crate) struct Writes {
    /// The newest preferences asked for, until their save lands.
    wanted: Option<(u64, Preferences)>,
    asked: u64,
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
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    let mut saving = Box::pin(async move { client.save_preferences(next).await });
    let runtime = s.svc.client.runtime();
    // The first poll sends the write to the engine's worker, which runs writes in the order it
    // gets them. Spawned tasks may start in any order, so it happens here.
    let queued = {
        let _entered = runtime.enter();
        saving
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
    };
    runtime.spawn(async move {
        let result = match queued {
            Poll::Ready(result) => result,
            Poll::Pending => saving.await,
        };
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
