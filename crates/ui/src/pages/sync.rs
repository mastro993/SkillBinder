//! The Sync page (Y1): while a remote is set, the status with one next action, the remote's
//! facts, with this device's name, under it, the skills not synced yet, and History; otherwise
//! the setup column, or what to do without Git (Y10). A Sync while skills changed on both sides
//! keeps the side chosen for each (Y9).

pub(crate) mod copy;
pub(crate) mod days;
mod history;
mod pending;
mod resolve;
mod setup;
mod status;
#[cfg(test)]
mod tests;

pub(crate) use resolve::choose;
pub(crate) use setup::CONNECT;
pub(crate) use status::MORE;

use crate::pages::explore::git_missing;
use crate::state::{Route, State, WindowState};
use crate::{short_work, toasts};
use history::History;
use resolve::Choices;
use rune::{El, col};
use rune_kit::{Button, ButtonSkin, ButtonVariant, Kit, Spinner};
use setup::Setup;
use skillbinder_design::tokens::{icon as glyph, space};
use skillbinder_proto::{AppResult, AppSnapshot, RemoteConfig, Side, SkillId, SyncAction};

/// Sync's part of the window. All of it outlives leaving the page, but what flashes in History.
#[derive(Default)]
pub(crate) struct SyncPage {
    setup: Setup,
    choices: Choices,
    history: History,
}

impl SyncPage {
    /// The side chosen for `slug`, if any.
    pub(crate) fn choice(&self, slug: &str) -> Option<Side> {
        self.choices.of(slug)
    }

    /// Whether every skill changed on both sides in `snapshot` has a choice.
    pub(crate) fn resolved(&self, snapshot: &AppSnapshot) -> bool {
        self.choices.complete(&snapshot.sync.conflicts)
    }

    /// Follows `snapshot`: choices last until a Sync or a check changes which skills changed on
    /// both sides.
    pub(super) fn follow(&mut self, snapshot: &AppSnapshot) {
        self.choices.follow(&snapshot.sync.conflicts);
    }

    pub(super) fn leave(&mut self) {
        self.history.leave();
    }
}

fn page(s: &mut State) -> Option<&mut SyncPage> {
    s.window.as_mut().map(|window| &mut window.pages.sync)
}

/// Whether the page shows a connected library.
fn shows(s: &State) -> bool {
    let window = s.window.as_ref();
    let open = window.is_some_and(|window| window.nav.route() == &Route::Sync);
    open && s.snapshot.sync.remote.is_some() && !git_missing(s)
}

/// The window arrived at a page: Sync reads History.
pub(crate) fn opened(s: &mut State) {
    if shows(s) {
        history::follow(s);
    }
}

/// Follows the snapshot that replaced `previous`: History is read again when the library's commit
/// moved, and the setup column offers the remote that was just disconnected.
pub(crate) fn follow(s: &mut State, previous: &AppSnapshot) {
    if let (Some(remote), None) = (&previous.sync.remote, &s.snapshot.sync.remote)
        && let Some(page) = page(s)
    {
        page.setup = Setup::of(remote);
    }
    opened(s);
}

/// Whether the page's controls are inactive: while other work or a Git operation runs.
pub(crate) fn inactive(s: &State) -> bool {
    s.gate.blocked_or_syncing(&s.snapshot)
}

/// A button reading `label` while its work runs, for the caller to make inactive. It looks as Kit's
/// loading button, which takes no focus, so a press from the keyboard would lose its place.
pub(crate) fn working(label: &str, k: &Kit) -> Button {
    Button::new(label)
        .skin(ButtonSkin::for_variant(k, ButtonVariant::Loading))
        .leading(Spinner::new().size(glyph::SM).build(k))
}

/// Runs one Git operation unless anything blocks it, and returns whether it started; the client
/// shows it as syncing until it returns. Push, Pull, and Sync end with a toast naming the remote
/// (Y7). A Sync of skills changed on both sides keeps the sides chosen (ADR 0039). A check that
/// fails shows on the page as Unreachable, not as an error. `landed` gets how it went.
pub(crate) fn synchronize(
    s: &mut State,
    action: SyncAction,
    landed: impl FnOnce(&mut State, &AppResult<()>) + Send + 'static,
) -> bool {
    if inactive(s) {
        return false;
    }
    let sync = &s.snapshot.sync;
    // The conflicts, not the state: a check that failed since keeps them and reads Unreachable.
    let window = s.window.as_ref().filter(|_| action == SyncAction::Sync);
    let chosen = window.and_then(|window| window.pages.sync.choices.answers(&sync.conflicts));
    let address = sync.remote.as_ref().map(RemoteConfig::address);
    let client = s.svc.client.clone();
    let synchronizing = async move {
        let synchronized = match chosen {
            Some(chosen) => client.resolve_sync(chosen).await,
            None => client.synchronize(action).await,
        };
        match synchronized {
            Err(_)
                if action == SyncAction::Refresh && client.snapshot().sync.last_error.is_some() =>
            {
                Ok(())
            }
            synchronized => synchronized.map(drop),
        }
    };
    short_work::run(s, synchronizing, move |s, result| {
        let done = address.and_then(|address| copy::done(action, &address));
        if let (Ok(()), Some(done), Some(window)) = (result, done, &mut s.window) {
            toasts::show(window, done);
        }
        landed(s, result);
    })
}

/// Undoes this device's change to `slug`, as Discard and the Undo of Restore do, unless anything
/// blocks it, and returns whether it started. `landed` gets how it went.
pub(crate) fn discard(
    s: &mut State,
    slug: SkillId,
    landed: impl FnOnce(&mut State, &AppResult<()>) + Send + 'static,
) -> bool {
    if inactive(s) {
        return false;
    }
    let (client, discarded) = (s.svc.client.clone(), slug.clone());
    let discarding = async move { client.discard_change(discarded).await };
    short_work::run(s, discarding, move |s, result| {
        if let (Ok(()), Some(window)) = (result, &mut s.window) {
            toasts::show(window, format!("Discarded the change to {slug}"));
        }
        landed(s, result);
    })
}

pub(crate) fn view(s: &State, window: &WindowState, k: &Kit, layer: &mut Vec<El>) -> El {
    if git_missing(s) {
        return setup::needs_git(s, k);
    }
    let shown = &window.pages.sync;
    let sync = &s.snapshot.sync;
    let Some(remote) = &sync.remote else {
        return setup::view(s, &shown.setup, k);
    };
    col()
        .key("sync-page")
        .w_full()
        .gap(space::MD)
        .children(status::card(s, window, k, layer))
        .child(status::facts(remote, &sync.device, k))
        .children(pending::view(s, shown, k))
        .children(history::view(s, &shown.history, k))
}
