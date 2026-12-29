//! What gets Git and the checks that find it. Install Git starts the system's installer through
//! the engine, Download Git opens Git's download page, and Copy, whose command box puts the
//! package manager's command on the clipboard, only starts the wait. The app then checks for Git
//! every 3 seconds on the window's clock, and on focus, until it is found.

use super::{Action, CHECK_EVERY, DOWNLOAD_URL, Status};
use crate::dialogs::skill_detail;
use crate::state::{Route, State};
use crate::{onboarding, toasts};
use rune::{Tx, WakeKey};
use skillbinder_proto::{AppError, AppSnapshot};

/// The checks' frames, apart from every other timer's.
const WAKE: WakeKey = WakeKey::new(4);

/// Takes `action`, then waits on Git.
pub(super) fn act(s: &mut State, action: Action, tx: &mut Tx) {
    match action {
        Action::Install => install(s),
        Action::Download => {
            let _ = tx.open_url(DOWNLOAD_URL);
        }
        Action::Copy => {}
    }
    wait(s, action);
}

/// The package manager's command was copied.
pub(super) fn copied(s: &mut State) {
    wait(s, Action::Copy);
}

fn wait(s: &mut State, action: Action) {
    if let Some(window) = &mut s.window {
        window.git.act(action);
    }
}

/// Starts the installer; one that cannot start ends the wait and says why.
fn install(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.error = None;
    }
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        if let Err(error) = client.install_git().await {
            app.update(move |s, _| could_not_start(s, error));
        }
    });
}

pub(super) fn could_not_start(s: &mut State, error: AppError) {
    if let Some(window) = &mut s.window {
        window.git.stop_waiting();
        window.error = Some(error);
    }
}

/// Whether the app checks for Git: while none is found, and onboarding's Git step shows or a page
/// that offers Install Git waits on it.
fn checks(s: &State) -> bool {
    s.snapshot.bootstrap.git_version.is_none() && (onboarding::shows_git(s) || page_waits(s))
}

/// Whether Settings, Explore, or Sync shows and waits on Git after an action on its Install Git.
fn page_waits(s: &State) -> bool {
    let waits = s.window.as_ref().is_some_and(|window| {
        let route = window.nav.route();
        let offers = matches!(route, Route::Settings | Route::Explore | Route::Sync);
        window.git.waiting.is_some() && offers
    });
    s.snapshot.bootstrap.onboarding.finished && waits
}

/// Follows the snapshot that replaced `previous`: once Git is found nothing waits on it,
/// the page waiting on it says so in a toast, and an open skill detail loads its preview.
pub(crate) fn follow(s: &mut State, previous: &AppSnapshot) {
    let Some(version) = &s.snapshot.bootstrap.git_version else {
        return;
    };
    if previous.bootstrap.git_version.is_some() {
        return;
    }
    let toast = page_waits(s).then(|| Status::Ready(version.clone()).text());
    if let Some(window) = &mut s.window {
        window.git.stop_waiting();
        if let Some(toast) = toast {
            toasts::show(window, toast);
        }
    }
    skill_detail::retry(s);
}

/// Checks for Git now, as the window regains focus, if the app checks for it at all.
pub(crate) fn check_now(s: &State) {
    if checks(s) {
        s.svc.client.check_git();
    }
}

/// Runs the checks' frame at `now`: one every [`CHECK_EVERY`] while the app checks for Git.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) {
    let checks = checks(s);
    let Some(window) = &mut s.window else {
        return;
    };
    let next = &mut window.git.next_check;
    if !checks {
        *next = None;
        return;
    }
    let later = now + CHECK_EVERY.as_secs_f64();
    let due = next.get_or_insert(later);
    if now >= *due {
        *due = later;
        s.svc.client.check_git();
    }
    tx.wake_at_key(WAKE, *due);
}
