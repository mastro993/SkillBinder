//! Onboarding headless (ADR 0046, layer 1). A first launch runs the real engine, whose home has
//! no agents; the other states show a fixture snapshot. No test presses Install Git: the engine
//! would start the system's real installer.

mod data_location;
mod first_launch;
mod git;

use super::{Place, place};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::OnboardingStep::{self, Agents, DataLocation, Git, Import};
use skillbinder_proto::{AppSnapshot, Onboarding, StepStatus};

fn onboarding(steps: &[(OnboardingStep, bool)]) -> Onboarding {
    Onboarding {
        steps: steps
            .iter()
            .map(|&(step, done)| StepStatus { step, done })
            .collect(),
        finished: false,
    }
}

/// `fixture` with onboarding at `steps`, each with whether it is done.
pub(super) fn at(fixture: Fixture, steps: &[(OnboardingStep, bool)]) -> AppSnapshot {
    let mut snapshot = fixture.build();
    snapshot.bootstrap.onboarding = onboarding(steps);
    snapshot
}

/// The eyebrow and the title the frame shows.
pub(super) fn heading(world: &World) -> (String, String) {
    let text = |key: &str| world.text_of(key).unwrap_or_default();
    (text("onboarding-eyebrow"), text("onboarding-title"))
}

/// `(eyebrow, title)` as [`heading`] reads them.
pub(super) fn step(number: usize, count: usize, title: &str) -> (String, String) {
    let eyebrow = format!("SkillBinder · Step {number} of {count}");
    (eyebrow, title.to_owned())
}

#[test]
fn the_frame_counts_only_the_steps_that_apply_and_moves_back_and_forward_through_done_steps() {
    let cases = [
        // Only the import applies: one step, no Back.
        (
            &[(Import, false)][..],
            None,
            Some((Import, 1, 1, None, None)),
        ),
        (
            &[(DataLocation, false), (Import, false)],
            None,
            Some((DataLocation, 1, 2, None, None)),
        ),
        // A done step before the current one is where Back returns, and from it Continue leads on.
        (
            &[(Agents, true), (Import, false)],
            None,
            Some((Import, 2, 2, Some(Agents), None)),
        ),
        (
            &[(Agents, true), (Import, false)],
            Some(Agents),
            Some((Agents, 1, 2, None, Some(Import))),
        ),
        // A step gone back to that no longer applies, or lies ahead, is not shown.
        (
            &[(DataLocation, false), (Import, false)],
            Some(Import),
            Some((DataLocation, 1, 2, None, None)),
        ),
        (
            &[(Import, false)],
            Some(Git),
            Some((Import, 1, 1, None, None)),
        ),
        // Every step done: onboarding is over.
        (&[(Import, true)], None, None),
    ];
    for (steps, back_to, expected) in cases {
        let place = place(&onboarding(steps), back_to);
        let expected = expected.map(|(step, number, count, back, forward)| Place {
            step,
            number,
            count,
            back,
            forward,
        });
        assert_eq!(place, expected, "{steps:?} back to {back_to:?}");
    }
}
