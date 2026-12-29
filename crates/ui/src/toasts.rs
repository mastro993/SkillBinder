//! The one seam for every toast, which all show at the window's bottom-right corner, under the
//! notices ([`crate::notices`]). The toast that confirms a change has the check-circle glyph; one
//! saying what failed has none. A newer one replaces the shown one. It closes after 5 seconds,
//! which the pointer pauses while it rests on it, and shows a close button while hovered. A
//! removal's toast has an Undo button, as has a skill's restored from Sync's History, an install's Show in Library, and an app update's Release
//! notes. A removed repository's Git cache is pruned once its toast closes; a newer toast replaces
//! it without closing it, which leaves the cache to the next prune.

#[cfg(test)]
mod tests;

use crate::pages::{library, sync};
use crate::removal::{self, Choice};
use crate::short_work;
use crate::state::{State, WindowState};
use rune::{El, Tx, WakeKey, text};
use rune_kit::{Kit, Toast as KitToast};
use skillbinder_design::icons::CHECK_CIRCLE;
use skillbinder_design::tokens::text as style;
use skillbinder_proto::{Repository, SkillId};
use std::time::Duration;

/// How long a toast shows, while nothing pauses it.
const SHOWN_FOR: Duration = Duration::from_secs(5);
/// The toast's frames, apart from the strip's.
const WAKE: WakeKey = WakeKey::new(2);

/// The toast the window shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Toast {
    message: String,
    tone: Tone,
    action: Option<Action>,
    timer: Timer,
    hovered: bool,
}

/// Whether the toast confirms a change or says what failed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tone {
    Done,
    Failed,
}

/// What the toast offers besides closing.
#[derive(Clone, Debug, PartialEq)]
enum Action {
    /// Saves back what a removal took away.
    Undo(Choice),
    /// Adds a removed repository back with its last listing.
    RestoreRepository(Box<Repository>),
    /// Undoes a Restore, discarding this skill's change.
    Discard(SkillId),
    /// Opens Library on this skill.
    ShowInLibrary(SkillId),
    /// Opens a SkillBinder release's page, at this address.
    ReleaseNotes(String),
}

/// How long the toast has left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Timer {
    /// It shows from the next frame, which starts its time.
    Starting,
    /// It closes at this time on the window's clock.
    Running { due: f64 },
    /// The pointer rests on it, with this many seconds left.
    Paused { left: f64 },
    /// A native check holds it.
    Held,
}

/// Shows `message` in the window, in place of any shown toast.
pub(crate) fn show(window: &mut WindowState, message: String) {
    window.toast = Some(Toast::new(message, Tone::Done, None));
}

/// Shows `message`, which says what failed, as [`show`] does.
pub(crate) fn fail(window: &mut WindowState, message: String) {
    window.toast = Some(Toast::new(message, Tone::Failed, None));
}

/// Shows `message` as [`show`] does, with an Undo button that saves `undo` back.
pub(crate) fn offer_undo(window: &mut WindowState, message: String, undo: Choice) {
    window.toast = Some(Toast::new(message, Tone::Done, Some(Action::Undo(undo))));
}

/// Shows `message` as [`show`] does, with an Undo button that adds `removed` back.
pub(crate) fn offer_repository(window: &mut WindowState, message: String, removed: Repository) {
    let undo = Action::RestoreRepository(Box::new(removed));
    window.toast = Some(Toast::new(message, Tone::Done, Some(undo)));
}

/// Shows `message` as [`show`] does, with an Undo button that discards the change to `skill`.
pub(crate) fn offer_discard(window: &mut WindowState, message: String, skill: SkillId) {
    let undo = Action::Discard(skill);
    window.toast = Some(Toast::new(message, Tone::Done, Some(undo)));
}

/// Shows `message` as [`show`] does, with a Show in Library button that opens Library on `skill`.
pub(crate) fn offer_library(window: &mut WindowState, message: String, skill: SkillId) {
    let library = Action::ShowInLibrary(skill);
    window.toast = Some(Toast::new(message, Tone::Done, Some(library)));
}

/// Shows `message` as [`show`] does, with a Release notes button that opens `url`.
pub(crate) fn offer_release_notes(window: &mut WindowState, message: String, url: String) {
    let notes = Action::ReleaseNotes(url);
    window.toast = Some(Toast::new(message, Tone::Done, Some(notes)));
}

impl Toast {
    fn new(message: String, tone: Tone, action: Option<Action>) -> Self {
        Self {
            message,
            tone,
            action,
            timer: Timer::Starting,
            hovered: false,
        }
    }

    /// What its Undo saves back.
    #[cfg(test)]
    pub(crate) fn undo(&self) -> Option<&Choice> {
        match &self.action {
            Some(Action::Undo(undo)) => Some(undo),
            Some(
                Action::RestoreRepository(_)
                | Action::Discard(_)
                | Action::ShowInLibrary(_)
                | Action::ReleaseNotes(_),
            )
            | None => None,
        }
    }
}

/// Runs the toast's frame at `now`: it starts its time, or closes once its time is up. A held
/// toast keeps showing, and once released, shows its whole time again.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) {
    let held = held(s);
    let Some(window) = &mut s.window else {
        return;
    };
    let Some(toast) = &mut window.toast else {
        return;
    };
    let whole = SHOWN_FOR.as_secs_f64();
    // Rune applies a frame no input in the window caused at once, so the toast asks for its
    // motion as it shows and as its time closes it.
    if toast.timer == Timer::Starting {
        tx.animated();
    }
    toast.timer = match (held, toast.timer) {
        (true, _) => Timer::Held,
        (false, Timer::Starting | Timer::Held) if toast.hovered => Timer::Paused { left: whole },
        (false, Timer::Starting | Timer::Held) => Timer::Running { due: now + whole },
        (false, timer) => timer,
    };
    match toast.timer {
        Timer::Running { due } if now >= due => {
            close(s);
            tx.animated();
        }
        Timer::Running { due } => tx.wake_at_key(WAKE, due),
        Timer::Starting | Timer::Paused { .. } | Timer::Held => {}
    }
}

/// The pointer entered the toast, pausing its time, or left it, resuming it.
fn hover(s: &mut State, hovered: bool, tx: &mut Tx) {
    let Some(toast) = s.window.as_mut().and_then(|window| window.toast.as_mut()) else {
        return;
    };
    let now = tx.clock();
    toast.hovered = hovered;
    toast.timer = match (hovered, toast.timer) {
        (true, Timer::Running { due }) => Timer::Paused {
            left: (due - now).max(0.0),
        },
        (false, Timer::Paused { left }) => Timer::Running { due: now + left },
        (_, timer) => timer,
    };
}

fn close(s: &mut State) {
    let closed = s.window.as_mut().and_then(|window| window.toast.take());
    let action = closed.and_then(|toast| toast.action);
    if let Some(Action::RestoreRepository(_)) = action {
        s.svc.client.prune_source_caches();
    }
}

/// Undo on a removed repository's toast: adds `removed` back with its last listing and no
/// network. The toast's prune waits for it, so the repository's cache stays.
fn restore_repository(s: &mut State, removed: Repository) {
    if let Some(window) = &mut s.window {
        window.toast = None;
    }
    let client = s.svc.client.clone();
    let restoring = async move {
        let restored = client.restore_repository(removed).await;
        client.prune_source_caches();
        restored
    };
    short_work::ask(s, restoring, |s, restored, _| {
        if let Err(error) = restored {
            s.show_error(error);
        }
    });
}

/// The shown toast, for Kit's toast region at the window's bottom-right corner, if one shows.
pub(crate) fn view(window: &WindowState, k: &Kit) -> Option<El> {
    let toast = window.toast.as_ref()?;
    let message = text(toast.message.as_str())
        .key("toast-message")
        .font(style::BODY_MD)
        .color(k.c.text_base)
        .wrap();
    let mut shown = KitToast::custom("toast", message).on_hover_change(hover);
    if toast.tone == Tone::Done {
        shown = shown.icon(k, &CHECK_CIRCLE);
    }
    shown = match toast.action.clone() {
        Some(Action::Undo(undo)) => shown.action(k, "Undo", true, move |s: &mut State, _| {
            if removal::restore(s, &undo) {
                close(s);
            }
        }),
        Some(Action::RestoreRepository(removed)) => {
            let undo = move |s: &mut State, _: &mut Tx| {
                restore_repository(s, removed.as_ref().clone());
            };
            shown.action(k, "Undo", true, undo)
        }
        Some(Action::Discard(skill)) => shown.action(k, "Undo", true, move |s: &mut State, _| {
            if sync::discard(s, skill.clone(), |_, _| {}) {
                close(s);
            }
        }),
        Some(Action::ShowInLibrary(skill)) => shown.action(
            k,
            "Show in Library",
            true,
            move |s: &mut State, tx: &mut Tx| {
                if library::reveal(s, &skill, tx) {
                    close(s);
                }
            },
        ),
        Some(Action::ReleaseNotes(url)) => shown.action(
            k,
            "Release notes",
            true,
            move |s: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&url);
                close(s);
            },
        ),
        None => shown,
    };
    if toast.hovered {
        shown = shown.on_close(close);
    }
    Some(shown.build(k))
}

/// Whether a native check holds the toast.
#[cfg(feature = "native-test")]
fn held(s: &State) -> bool {
    s.holds.toast
}

/// Whether a native check holds the toast: never, outside a `native-test` build.
#[cfg(not(feature = "native-test"))]
fn held(_: &State) -> bool {
    false
}
