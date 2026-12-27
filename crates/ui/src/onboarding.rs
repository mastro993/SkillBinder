//! Onboarding (ADR 0010), in place of the shell until it finishes: the steps that apply, from the
//! engine, and where the window stands among them. A step's view lives in its own module, and
//! [`view`] frames it.
//!
//! The engine derives the steps from saved facts, so the window keeps only what those lack: the
//! step Back returned to, the step held for a moment while its outcome shows, and what the steps
//! ask before they save.

mod agents;
mod command_line;
mod connect;
mod data_location;
mod git;
mod import;
mod offers;
#[cfg(test)]
mod tests;
mod view;

pub(crate) use view::view;

use crate::dialogs::ImportSkills;
use crate::state::State;
use offers::Offers;
use rune::{Tx, WakeKey};
use skillbinder_proto::{AppSnapshot, Onboarding, OnboardingStep};
use std::collections::BTreeSet;
use std::time::Duration;

/// How long a step's outcome, such as "Git <version> is ready", shows before the frame moves on
/// (T6).
const READY_FOR: Duration = Duration::from_secs(1);
/// The held step's frame, apart from every other timer's.
const WAKE: WakeKey = WakeKey::new(5);

/// The step the frame shows and where it stands among the steps that apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    step: OnboardingStep,
    /// Its position among the steps that apply, from 1.
    number: usize,
    /// How many steps apply.
    count: usize,
    /// The step Back returns to.
    back: Option<OnboardingStep>,
    /// The step Continue leads to, while the shown step is done.
    forward: Option<OnboardingStep>,
}

impl Place {
    fn eyebrow(&self) -> String {
        format!("SkillBinder · Step {} of {}", self.number, self.count)
    }

    /// Whether the step is done, so the frame shows it only because Back returned to it.
    fn settled(&self) -> bool {
        self.forward.is_some()
    }
}

/// Where the frame stands: the step gone `back_to`, while it applies before the first step not
/// done, or else that step; `None` once every step is done. Going forward to the first step not
/// done shows it, since `back_to` then no longer comes before it.
fn place(onboarding: &Onboarding, back_to: Option<OnboardingStep>) -> Option<Place> {
    let steps = &onboarding.steps;
    let current = steps.iter().position(|status| !status.done)?;
    let shown = back_to
        .and_then(|step| {
            let mut done = steps.iter().take(current);
            done.position(|status| status.step == step)
        })
        .unwrap_or(current);
    let at = |index: usize| steps.get(index).map(|status| status.step);
    Some(Place {
        step: at(shown)?,
        number: shown + 1,
        count: steps.len(),
        back: shown.checked_sub(1).and_then(at),
        forward: (shown < current).then(|| at(shown + 1)).flatten(),
    })
}

/// What the window keeps while onboarding shows.
#[derive(Default)]
pub(crate) struct Frame {
    /// The step Back returned to, shown while it comes before the first step not done.
    back_to: Option<OnboardingStep>,
    /// Where the frame stays while a step's outcome shows, though the step may no longer apply.
    held: Option<Held>,
    /// The global skill directories Choose your agents shows unticked, once a tile is toggled and
    /// until Continue saves them.
    unticked: Option<BTreeSet<String>>,
    offers: Offers,
    /// The import step's list, once the step shows.
    pub(crate) import: Option<Box<ImportSkills>>,
}

/// A step the frame stays on, and until when.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    place: Place,
    until: Until,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Until {
    /// Something else ends it: Install returns, or the user presses Continue.
    Told,
    /// Its outcome shows from the next frame, which starts its time.
    Starting,
    /// The frame moves on at this time on the window's clock.
    At(f64),
}

impl Held {
    /// Stays on `place` for [`READY_FOR`].
    fn moment(place: Place) -> Self {
        let until = Until::Starting;
        Self { place, until }
    }
}

/// The step the window shows, if onboarding shows one.
fn shown(s: &State) -> Option<Place> {
    let frame = &s.window.as_ref()?.onboarding;
    match &frame.held {
        Some(held) => Some(held.place),
        None => place(&s.snapshot.bootstrap.onboarding, frame.back_to),
    }
}

/// Whether the window shows the Git step.
pub(crate) fn shows_git(s: &State) -> bool {
    !s.snapshot.bootstrap.onboarding.finished
        && shown(s).is_some_and(|place| place.step == OnboardingStep::Git)
}

/// Whether the step's controls do nothing: a change runs, or the frame stays while an outcome
/// shows and then moves on by itself.
fn still(s: &State) -> bool {
    let window = s.window.as_ref();
    let held = window.is_some_and(|window| window.onboarding.held.is_some());
    held || s.gate.blocked(&s.snapshot)
}

/// Runs `edit` on what the window keeps for onboarding.
fn edit(s: &mut State, edit: impl FnOnce(&mut Frame)) {
    if let Some(window) = &mut s.window {
        edit(&mut window.onboarding);
    }
}

/// Goes to `step`: back to a done one, or on from there.
fn go(s: &mut State, step: OnboardingStep) {
    edit(s, |frame| frame.back_to = Some(step));
}

/// Follows the snapshot that replaced `previous`: once Git is found, the Git step stays up reading
/// "Git <version> is ready" for a moment, though it no longer applies (T6). Finished, onboarding
/// leaves nothing behind.
pub(crate) fn follow(s: &mut State, previous: &AppSnapshot) {
    let (was, now) = (&previous.bootstrap, &s.snapshot.bootstrap);
    let Some(window) = &mut s.window else {
        return;
    };
    if now.onboarding.finished {
        window.onboarding = Frame::default();
    }
    if was.git_version.is_some() || now.git_version.is_none() {
        return;
    }
    window.git.stop_waiting();
    let shown = place(&was.onboarding, window.onboarding.back_to);
    let git = shown.filter(|place| !now.onboarding.finished && place.step == OnboardingStep::Git);
    if let Some(place) = git {
        window.onboarding.held = Some(Held::moment(place));
    }
}

/// Runs the frame at `now`, returning whether it moved on from a held step. The step it shows then
/// reads what it needs, once.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    if s.window.is_none() || s.snapshot.bootstrap.onboarding.finished {
        return false;
    }
    let moved = leave_held(s, now, tx);
    match shown(s).map(|place| place.step) {
        Some(OnboardingStep::CommandLine) => offers::read_command(s),
        Some(OnboardingStep::ConnectAgents) => {
            offers::read_command(s);
            offers::read_clients(s);
        }
        Some(OnboardingStep::Import) => import::start(s),
        Some(OnboardingStep::DataLocation | OnboardingStep::Git | OnboardingStep::Agents)
        | None => {}
    }
    moved
}

/// Ends the held step once its moment is up, which settles the agents step. One that would settle
/// while something blocks waits for it.
fn leave_held(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let blocked = s.gate.blocked(&s.snapshot);
    let Some(window) = &mut s.window else {
        return false;
    };
    let Some(held) = &mut window.onboarding.held else {
        return false;
    };
    if held.until == Until::Starting {
        held.until = Until::At(now + READY_FOR.as_secs_f64());
    }
    let Until::At(due) = held.until else {
        return false;
    };
    if now < due {
        tx.wake_at_key(WAKE, due);
        return false;
    }
    let settles = held.place.step == OnboardingStep::ConnectAgents;
    if settles && blocked {
        return false;
    }
    window.onboarding.held = None;
    if settles {
        connect::settle(s);
    }
    tx.animated();
    true
}
