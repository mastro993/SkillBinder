//! The commands the window shows to copy, and the moment a Copy reads Copied after it copied.

use crate::state::State;
use rune::{El, Tx, WakeKey};
use rune_kit::{CopyButton, Kit};
use skillbinder_design::code_block::code_block;

/// The confirmation's frames, apart from every other timer's.
const WAKE: WakeKey = WakeKey::new(3);

/// The block copied last, while its Copy reads Copied.
pub(crate) struct Copied {
    key: String,
    /// When its Copy reads Copy again, on the window's clock.
    due: f64,
}

/// The block keyed `key` holding `command`; `after` runs once Copy put it on the clipboard.
pub(crate) fn command(
    s: &State,
    key: &str,
    command: &str,
    after: impl Fn(&mut State) + 'static,
    k: &Kit,
) -> El {
    let copied = s.window.as_ref().and_then(|window| window.copied.as_ref());
    let shown = copied.is_some_and(|copied| copied.key == key);
    let copied_key = key.to_owned();
    let on_copy = move |s: &mut State, tx: &mut Tx| {
        if let Some(window) = &mut s.window {
            window.copied = Some(Copied {
                key: copied_key.clone(),
                due: tx.clock() + CopyButton::DEFAULT_DURATION,
            });
        }
        after(s);
    };
    code_block(key, command, shown, on_copy, k)
}

/// Runs the confirmation's frame at `now`, returning whether it ended.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let Some(window) = &mut s.window else {
        return false;
    };
    let ended = window.copied.take_if(|copied| now >= copied.due).is_some();
    if let Some(copied) = &window.copied {
        tx.wake_at_key(WAKE, copied.due);
    }
    ended
}
