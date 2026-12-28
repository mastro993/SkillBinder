//! The Add repository dialog (R1): one Git URL field that lists the repository's skills before
//! anything is saved. Listing starts when typing pauses, or on Enter; "Listing…", then
//! "<owner/repo> · N skills" over the slugs found, and only then is Add, the primary button,
//! enabled. Each problem shows one line and adds nothing.

#[cfg(test)]
mod tests;
mod view;

pub(super) use view::view;

use super::DialogState;
use crate::pages::explore::{added, git_missing};
use crate::state::{State, WindowState};
use crate::toasts;
use rune::machine::Attempt;
use rune::{TextEdit, Tx, WakeKey};
use skillbinder_proto::{Repository, RepositoryListing, RepositoryProblem, owner_repo};
use std::time::Duration;

/// How long typing pauses before the URL is listed.
const PAUSE: Duration = Duration::from_millis(450);
/// The pause's frames, apart from every other timer's.
const WAKE: WakeKey = WakeKey::new(7);

/// Where the dialog's URL stands.
enum Lookup {
    /// Nothing is typed, or the pause runs until this time on the window's clock.
    Idle(Option<f64>),
    Listing(Attempt),
    /// The slugs the repository holds; Add adds it.
    Found(Vec<String>),
    /// Add is saving the repository.
    Adding(Attempt, Vec<String>),
    Problem(RepositoryProblem),
}

/// The open Add repository dialog.
pub(crate) struct AddRepository {
    url: TextEdit,
    lookup: Lookup,
    /// The button that opened it, which takes the focus back once it closes.
    opener: &'static str,
}

impl AddRepository {
    fn url(&self) -> &str {
        self.url.text.trim()
    }
}

/// Opens the dialog on an empty field, which takes the focus, from the button keyed `opener`.
pub(crate) fn open(s: &mut State, opener: &'static str, tx: &mut Tx) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::AddRepository(Box::new(AddRepository {
            url: TextEdit::default(),
            lookup: Lookup::Idle(None),
            opener,
        }));
        tx.focus_when_shown("add-repository-url", false);
    }
}

fn open_in(window: Option<&mut WindowState>) -> Option<&mut AddRepository> {
    match &mut window?.dialog {
        DialogState::AddRepository(dialog) => Some(dialog),
        _ => None,
    }
}

/// Typing drops what was listed and lists the new URL once typing pauses.
fn edited(s: &mut State, tx: &mut Tx) {
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    let due = tx.clock() + PAUSE.as_secs_f64();
    dialog.lookup = Lookup::Idle(Some(due));
    tx.wake_at_key(WAKE, due);
}

/// Runs the pause's frame at `now`, returning whether the URL is listed now that it is over.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return false;
    };
    let Lookup::Idle(Some(due)) = dialog.lookup else {
        return false;
    };
    if now < due {
        tx.wake_at_key(WAKE, due);
        return false;
    }
    dialog.lookup = Lookup::Idle(None);
    list(s);
    true
}

/// Enter adds the repository once its skills show, and lists it otherwise.
fn entered(s: &mut State) {
    match open_in(s.window.as_mut()).map(|dialog| &dialog.lookup) {
        Some(Lookup::Found(_)) => add(s),
        Some(Lookup::Idle(_) | Lookup::Problem(_)) => list(s),
        Some(Lookup::Listing(_) | Lookup::Adding(..)) | None => {}
    }
}

/// Lists the field's URL, unless nothing is typed or Git is missing.
fn list(s: &mut State) {
    if git_missing(s) {
        return;
    }
    let attempt = s.attempts.next();
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    let url = dialog.url().to_owned();
    if url.is_empty() {
        return;
    }
    dialog.lookup = Lookup::Listing(attempt);
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let listing = client.list_repository(url).await;
        app.update(move |s, tx| listed(s, attempt, listing, tx));
    });
}

/// Shows what listing `attempt` found, unless the URL changed since or the dialog closed.
fn listed(
    s: &mut State,
    attempt: Attempt,
    listing: Result<RepositoryListing, RepositoryProblem>,
    tx: &mut Tx,
) {
    if let Some(dialog) = open_in(s.window.as_mut())
        && matches!(dialog.lookup, Lookup::Listing(waiting) if waiting == attempt)
    {
        dialog.lookup = match listing {
            Ok(listing) => Lookup::Found(listing.slugs),
            Err(problem) => Lookup::Problem(problem),
        };
        tx.animated();
    }
}

/// Adds the listed repository.
fn add(s: &mut State) {
    let attempt = s.attempts.next();
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    let Lookup::Found(slugs) = &mut dialog.lookup else {
        return;
    };
    let slugs = std::mem::take(slugs);
    dialog.lookup = Lookup::Adding(attempt, slugs);
    let url = dialog.url().to_owned();
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let added = client.add_repository(url).await;
        app.update(move |s, tx| landed(s, attempt, added, tx));
    });
}

/// Add returned: the dialog closes, the toast says so, and the new row shows expanded; or the
/// dialog says why nothing was added. The user may have closed it since.
fn landed(
    s: &mut State,
    attempt: Attempt,
    result: Result<Repository, RepositoryProblem>,
    tx: &mut Tx,
) {
    let Some(window) = &mut s.window else {
        return;
    };
    let adding = |dialog: &&mut AddRepository| matches!(dialog.lookup, Lookup::Adding(waiting, _) if waiting == attempt);
    let waiting = open_in(Some(&mut *window)).filter(adding);
    match (result, waiting) {
        (Ok(repository), waiting) => {
            if waiting.is_some() {
                window.dialog = DialogState::None;
            }
            toasts::show(window, format!("Added {}", owner_repo(&repository.url)));
            added(window, &repository);
        }
        (Err(problem), Some(dialog)) => dialog.lookup = Lookup::Problem(problem),
        (Err(_), None) => {}
    }
    tx.animated();
}
