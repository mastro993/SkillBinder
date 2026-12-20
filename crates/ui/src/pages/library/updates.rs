//! Library's update control at the header's end: while Update all runs, a circle counts its
//! progress; while sources are checked, a spinner; without Git, a disabled check that says why;
//! otherwise Update skills while a skill has an update, and Check for skill updates when none
//! has. Update all reports on the snapshot, so its outcome reaches the page from the menu bar
//! menu too, and shows above the list until the page changes.

use crate::skill_updates::available;
use crate::state::{Route, State};
use rune::{El, el};
use rune_kit::{IconButton, IconButtonVariant, Kit, ProgressCircle, Spinner};
use skillbinder_design::icons::{REFRESH, UPLOAD_CIRCLE};
use skillbinder_design::tokens::space;
use skillbinder_proto::{AppSnapshot, UpdateOutcome};

/// Why checking for updates is unavailable.
const CHECK_NEEDS_GIT: &str = "Install Git to check for updates";

pub(super) fn control(s: &State, k: &Kit) -> El {
    let snapshot = &s.snapshot;
    let blocked = s.gate.blocked(snapshot);
    if let Some((done, total)) = snapshot.updating {
        let progress = match total {
            0 => 1.0,
            total => done as f32 / total as f32,
        };
        el().key("library-update-progress")
            .size(space::CONTROL_SM, space::CONTROL_SM)
            .center()
            .help(format!("Updating {done} of {total} skills"))
            .child(
                ProgressCircle::new(progress)
                    .size(space::CONTROL_SM)
                    .build(k),
            )
    } else if snapshot.checking {
        el().key("library-checking")
            .size(space::CONTROL_SM, space::CONTROL_SM)
            .center()
            .help("Checking skill updates")
            .child(Spinner::new().build(k))
    } else if snapshot.bootstrap.git_version.is_none() {
        IconButton::new(&REFRESH)
            .variant(IconButtonVariant::Ghost)
            .label("Check for skill updates")
            .help(CHECK_NEEDS_GIT)
            .aria_disabled(true)
            .build(k)
            .key("library-check-updates-needs-git")
    } else if available(snapshot).is_empty() {
        IconButton::new(&REFRESH)
            .variant(IconButtonVariant::Ghost)
            .label("Check for skill updates")
            .help("Check for skill updates")
            .aria_disabled(blocked)
            .on_press(check_now)
            .build(k)
            .key("library-check-updates")
    } else {
        IconButton::new(&UPLOAD_CIRCLE)
            .variant(IconButtonVariant::Ghost)
            .label("Update skills")
            .help("Update skills")
            .aria_disabled(s.gate.refuses_update_all(snapshot))
            .on_press(|s: &mut State| update_all(s))
            .build(k)
            .key("library-update-skills")
    }
}

/// Checks every source now, unless anything blocks or a check runs; a refused check shows in
/// the error notice, which the next check or update clears.
fn check_now(s: &mut State) {
    if s.gate.blocked(&s.snapshot) || s.snapshot.checking {
        return;
    }
    clear_error(s);
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        if let Err(error) = client.check_now().await {
            app.update(move |s, _| {
                if let Some(window) = &mut s.window {
                    window.error = Some(error);
                }
            });
        }
    });
}

/// Updates every skill with an update, from the window or the menu bar menu, refused whenever
/// the window refuses it. The run reports its progress and outcome on the snapshot; a refused
/// run shows in the window's error notice.
pub(crate) fn update_all(s: &mut State) {
    if s.gate.refuses_update_all(&s.snapshot) {
        return;
    }
    clear_error(s);
    let app = s.svc.app.clone();
    let run = s.svc.client.update_all();
    s.svc.client.runtime().spawn(async move {
        if let Err(error) = run.await {
            app.update(move |s, _| {
                if let Some(window) = &mut s.window {
                    window.error = Some(error);
                }
            });
        }
    });
}

/// A new check or update replaces what the last refused one showed.
fn clear_error(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.error = None;
    }
}

/// The outcome of an Update all that finished between `shown` and `latest`: a new outcome, or
/// the same as the last one once a run ends.
pub(crate) fn finished<'a>(
    shown: &AppSnapshot,
    latest: &'a AppSnapshot,
) -> Option<&'a UpdateOutcome> {
    latest.update_all_outcome.as_ref().filter(|outcome| {
        shown.updating.is_some() || shown.update_all_outcome.as_ref() != Some(*outcome)
    })
}

/// Library on the Updates filter with the last Update all's outcome, where the menu bar menu's
/// failed `Updated n · m failed` leads.
pub(crate) fn show_updates(s: &mut State) {
    s.open_window();
    s.navigate(|nav| nav.go(Route::Library));
    let outcome = s.snapshot.update_all_outcome.clone();
    if let Some(window) = &mut s.window
        && window.nav.route() == &Route::Library
    {
        window.pages.library.filter.updates = true;
        window.update_outcome = outcome;
    }
}

#[cfg(test)]
mod tests;
