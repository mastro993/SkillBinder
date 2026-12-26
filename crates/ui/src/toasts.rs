//! The one seam for every toast: nothing else builds or shows Kit's toasts, so they all show at
//! the window's bottom-right corner. The toast that confirms a change has the check-circle glyph.
//! A newer one replaces the shown one. It closes after 5 seconds, which the pointer pauses while
//! it rests on it, and shows a close button while hovered. A removal's toast has an Undo button.

#[cfg(test)]
mod tests;

use crate::removal::{self, Choice};
use crate::state::{State, WindowState};
use rune::{El, Tx, WakeKey, text};
use rune_kit::{Kit, Toast as KitToast};
use skillbinder_design::icons::CHECK_CIRCLE;
use skillbinder_design::tokens::text as style;
use std::time::Duration;

/// How long a toast shows, while nothing pauses it.
const SHOWN_FOR: Duration = Duration::from_secs(5);
/// The toast's frames, apart from the strip's.
const WAKE: WakeKey = WakeKey::new(2);

/// The toast the window shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Toast {
    message: String,
    /// What Undo saves back, on a removal's toast.
    undo: Option<Choice>,
    timer: Timer,
    hovered: bool,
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
    window.toast = Some(Toast::new(message, None));
}

/// Shows `message` as [`show`] does, with an Undo button that saves `undo` back.
pub(crate) fn offer_undo(window: &mut WindowState, message: String, undo: Choice) {
    window.toast = Some(Toast::new(message, Some(undo)));
}

impl Toast {
    fn new(message: String, undo: Option<Choice>) -> Self {
        Self {
            message,
            undo,
            timer: Timer::Starting,
            hovered: false,
        }
    }

    /// What its Undo saves back.
    #[cfg(test)]
    pub(crate) fn undo(&self) -> Option<&Choice> {
        self.undo.as_ref()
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
            window.toast = None;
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
    if let Some(window) = &mut s.window {
        window.toast = None;
    }
}

/// The shown toast, for Kit's toast region at the window's bottom-right corner, if one shows.
pub(crate) fn view(window: &WindowState, k: &Kit) -> Option<El> {
    let toast = window.toast.as_ref()?;
    let message = text(toast.message.as_str())
        .key("toast-message")
        .font(style::BODY_MD)
        .color(k.c.text_base);
    let mut shown = KitToast::custom("toast", message)
        .icon(k, &CHECK_CIRCLE)
        .on_hover_change(hover);
    if let Some(undo) = toast.undo.clone() {
        shown = shown.action(k, "Undo", true, move |s: &mut State, _| {
            if removal::restore(s, &undo) {
                close(s);
            }
        });
    }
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
