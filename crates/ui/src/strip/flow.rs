//! How the strip runs: blocking the app for a change, following the change on each frame, ending
//! the strip once the change returns, and the Done pill's Review and Close. The change itself is
//! the [`Gate`]'s, which outlives the window, so a window opened while it runs adopts its strip.

use super::{Finish, Reveal, Shown, Strip, Tick};
use crate::activity::{Activity, Landing};
use crate::dialogs::DialogState;
use crate::dialogs::copies_review::{self, library_copies};
use crate::state::{Change, Gate, State, WindowState};
use crate::toasts;
use rune::{Tx, WakeKey};
use skillbinder_proto::{AppError, AppResult};
use std::future::Future;

/// The strip's frames, apart from the toast's.
const WAKE: WakeKey = WakeKey::new(1);

/// Runs `operation`, a blocking change, on the client's runtime, refusing new changes until it
/// returns and, in a window, until its strip ends; then `returned` gets its result on the UI
/// thread. Refused, with `operation` dropped and `returned` never called, while anything blocks a
/// change.
pub(crate) fn block<F>(
    s: &mut State,
    activity: Activity,
    operation: F,
    returned: impl FnOnce(&mut State, AppResult<Landing>) + Send + 'static,
) where
    F: Future<Output = AppResult<Landing>> + Send + 'static,
{
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    s.gate.change = Some(Change::Running(activity.clone()));
    if let Some(window) = &mut s.window {
        window.strip = Some(Strip::new(activity, Reveal::After));
        window.error = None;
    }
    let app = s.svc.app.clone();
    let runtime = s.svc.client.runtime();
    let handle = runtime.spawn(operation);
    runtime.spawn(async move {
        let result = handle.await.unwrap_or_else(|_| Err(AppError::storage()));
        app.update(move |s, _| {
            land(s, &result);
            returned(s, result);
        });
    });
}

/// The blocking change returned: a window's strip ends once it has shown long enough, and a
/// refusal shows in the error notice; with no strip, the gate takes changes again at once. The
/// snapshot already holds the change's copies, as the change refreshed it before returning.
fn land(s: &mut State, result: &AppResult<Landing>) {
    let window = s.window.as_mut();
    let Some((strip, error)) =
        window.and_then(|window| Some((window.strip.as_mut()?, &mut window.error)))
    else {
        s.gate.change = None;
        return;
    };
    s.gate.change = Some(Change::Showing);
    match result {
        Ok(landing) => strip.land(landing.clone()),
        Err(refused) => {
            strip.fail();
            *error = Some(refused.clone());
        }
    }
}

/// A window opening while a change runs, such as one the menu started, adopts its strip, shown
/// at once at the progress so far.
pub(crate) fn adopt(window: &mut WindowState, gate: &Gate, s: &skillbinder_proto::AppSnapshot) {
    if let Some(activity) = gate.running() {
        let mut strip = Strip::new(activity.clone(), Reveal::AtOnce);
        strip.follow(s.activation.as_ref());
        window.strip = Some(strip);
    }
}

/// Runs the strip's frame at `now`: it follows the published progress and the copies that wait,
/// shows once due, and ends once its time is up.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) {
    let held = held(s);
    let copies = library_copies(&s.snapshot);
    let Some(window) = &mut s.window else {
        return;
    };
    let Some(strip) = &mut window.strip else {
        return;
    };
    strip.follow(s.snapshot.activation.as_ref());
    strip.recount(copies);
    let drawn = strip.drawn.clone();
    let mut resolved = false;
    match strip.tick(now, held, copies) {
        Tick::Stays(Some(due)) => tx.wake_at_key(WAKE, due),
        Tick::Stays(None) | Tick::Ends(Finish::Done) => {}
        Tick::Ends(Finish::Resolved) => resolved = true,
        Tick::Ends(Finish::Toast(message)) => {
            window.strip = None;
            s.gate.change = None;
            toasts::show(window, message);
        }
        Tick::Ends(Finish::Closed) => {
            window.strip = None;
            s.gate.change = None;
        }
    }
    if resolved {
        close(s, false);
    }
    // Rune applies a frame no input in the window caused at once, so the reveal, a new percent,
    // the landing's 100%, the Done pill and the end ask for their motion.
    let strip = s.window.as_mut().and_then(|window| window.strip.as_mut());
    let shown = strip.map(|strip| {
        strip.drawn = strip.shown();
        strip.drawn.clone()
    });
    if shown != Some(drawn) {
        tx.animated();
    }
}

/// Closes the Done pill, opening the review of the copies that wait when `review` is true. The
/// strip's own frame calls it without a review once no copy waits.
pub(crate) fn close(s: &mut State, review: bool) {
    let Some(window) = &mut s.window else {
        return;
    };
    if !matches!(
        window.strip.as_ref().map(Strip::shown),
        Some(Shown::Done(_))
    ) {
        return;
    }
    window.strip = None;
    s.gate.change = None;
    copies_review::mark_asked(s);
    if review {
        copies_review::open(s);
    }
}

/// Opens the review of the copies that wait for the user, as the menu's attention item does:
/// through the Done pill's Review while it shows, otherwise once nothing blocks the window and
/// no other dialog is open.
pub(crate) fn review_copies(s: &mut State) {
    let Some(window) = &s.window else {
        return;
    };
    let done = matches!(
        window.strip.as_ref().map(Strip::shown),
        Some(Shown::Done(_))
    );
    let free = matches!(
        window.dialog,
        DialogState::None | DialogState::CopiesReview(_)
    );
    if done {
        close(s, true);
    } else if free && !s.gate.blocked(&s.snapshot) {
        copies_review::open(s);
    }
}

/// Whether a native check holds the strip, which then shows 50% and never ends.
#[cfg(feature = "native-test")]
pub(super) fn held(s: &State) -> bool {
    s.holds.strip
}

/// Whether a native check holds the strip: never, outside a `native-test` build.
#[cfg(not(feature = "native-test"))]
pub(super) fn held(_: &State) -> bool {
    false
}
