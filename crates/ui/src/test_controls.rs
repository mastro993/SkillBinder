//! `native-test` only (ADR 0046): one keyed element, `test-controls`, whose custom accessibility
//! actions are the holds a native check runs through the inspector, so a state that real timing
//! passes too fast to catch stays on screen. Its description says what is held. Other builds
//! have no such element.

#[cfg(test)]
mod tests;

use crate::state::State;
use rune::{El, el};

pub(crate) const KEY: &str = "test-controls";

/// What a native check holds: the activation progress strip and its end toast
/// (`docs/features/native/activation-progress.md`), which read these once they are on Rune.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    pub(crate) strip: bool,
    pub(crate) toast: bool,
}

/// A hold's custom action: its id, which the inspector's `action` call names as `customId`, its
/// label, and what it changes.
type HoldAction = (&'static str, &'static str, fn(&mut Holds));

const ACTIONS: [HoldAction; 4] = [
    ("hold-strip", "Hold the progress strip", |h| h.strip = true),
    ("release-strip", "Release the progress strip", |h| {
        h.strip = false
    }),
    ("hold-toast", "Hold the end toast", |h| h.toast = true),
    ("release-toast", "Release the end toast", |h| {
        h.toast = false
    }),
];

pub(crate) fn view(holds: Holds) -> El {
    let Holds { strip, toast } = holds;
    let held = |on: bool| if on { "held" } else { "released" };
    let controls = el()
        .key(KEY)
        .role("group")
        .label("Test controls")
        .append_control_description(format!("strip {}, toast {}", held(strip), held(toast)));
    ACTIONS
        .into_iter()
        .fold(controls, |controls, (id, label, hold)| {
            controls.a11y_action(id, label, move |s: &mut State, _| hold(&mut s.holds))
        })
}
