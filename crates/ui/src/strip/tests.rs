//! The strip's timing as a model on explicit times, then the app's: blocking input from the
//! click, the strip after 300 ms, its toast or Done pill, and a refused change.

mod app;

use super::{Finish, Reveal, Shown, Strip, Tick};
use crate::activity::{Activity, Landing};
use skillbinder_proto::{ActivationProgress, ActivationStep, CopyState, ManagedCopy, SkillId};

fn switching() -> Strip {
    Strip::new(
        Activity::Switching {
            preset: "Review".into(),
        },
        Reveal::After,
    )
}

fn waiting() -> Vec<ManagedCopy> {
    vec![ManagedCopy {
        skill: SkillId("pdf".into()),
        directory: "/h/.claude/skills".into(),
        state: CopyState::Conflict,
    }]
}

#[test]
fn the_strip_shows_after_300_ms_and_stays_at_least_500_ms() {
    let mut strip = switching();
    assert_eq!(strip.tick(1.0, false, &[]), Tick::Stays(Some(1.3)));
    assert_eq!(strip.shown(), Shown::Blocker);
    assert_eq!(strip.tick(1.3, false, &[]), Tick::Stays(None));
    assert_eq!(strip.shown(), Shown::Working(0));
    strip.land(Landing::default());
    assert_eq!(strip.tick(1.4, false, &[]), Tick::Stays(Some(1.8)));
    assert_eq!(strip.shown(), Shown::Working(100));
    let toast = Finish::Toast("Switched to Review".into());
    assert_eq!(strip.tick(1.8, false, &[]), Tick::Ends(toast));
}

#[test]
fn a_change_that_lands_before_the_reveal_ends_at_once_in_its_toast() {
    let mut strip = switching();
    strip.tick(1.0, false, &[]);
    strip.land(Landing::default());
    let toast = Finish::Toast("Switched to Review".into());
    assert_eq!(strip.tick(1.1, false, &[]), Tick::Ends(toast));
}

#[test]
fn a_refused_change_ends_without_a_toast_once_shown_long_enough() {
    let mut strip = switching();
    strip.tick(0.0, false, &[]);
    strip.tick(0.3, false, &[]);
    strip.fail();
    assert_eq!(strip.tick(0.4, false, &[]), Tick::Stays(Some(0.8)));
    assert_eq!(strip.tick(0.8, false, &[]), Tick::Ends(Finish::Closed));
}

#[test]
fn copies_that_wait_end_it_in_the_done_pill_which_follows_their_count() {
    let mut strip = switching();
    strip.tick(0.0, false, &[]);
    strip.land(Landing::default());
    // A change that never showed shows the Done pill at once.
    assert_eq!(strip.tick(0.1, false, &waiting()), Tick::Ends(Finish::Done));
    assert_eq!(strip.shown(), Shown::Done(1));
    assert_eq!(strip.tick(5.0, false, &waiting()), Tick::Stays(None));
    let mut two = waiting();
    two.extend(waiting().into_iter().map(|mut copy| {
        copy.skill = SkillId("sql".into());
        copy
    }));
    strip.recount(&two);
    assert_eq!(strip.shown(), Shown::Done(2));
    // Once none waits, it keeps its count for the frame that ends it.
    strip.recount(&[]);
    assert_eq!(strip.shown(), Shown::Done(2));
    assert_eq!(strip.tick(6.0, false, &[]), Tick::Ends(Finish::Resolved));
}

#[test]
fn the_percent_never_goes_down_and_the_tooltip_names_the_step() {
    let mut strip = switching();
    let step = |removing| ActivationStep {
        skill: SkillId("pdf".into()),
        directory: "/h/.claude/skills".into(),
        removing,
    };
    let progress = |done, step| ActivationProgress {
        done,
        total: 4,
        step,
    };
    strip.follow(Some(&progress(2, Some(step(false)))));
    strip.follow(Some(&progress(1, None)));
    strip.follow(None);
    strip.tick(0.0, false, &[]);
    strip.tick(0.3, false, &[]);
    assert_eq!(strip.shown(), Shown::Working(50));
    let place = |_: &str| "Claude Code".to_owned();
    assert_eq!(
        strip.tooltip(place),
        "Switching to Review\nCopying pdf → Claude Code"
    );
    strip.follow(Some(&progress(3, Some(step(true)))));
    assert_eq!(
        strip.tooltip(place),
        "Switching to Review\nRemoving pdf from Claude Code"
    );
}

#[test]
fn a_held_strip_shows_once_due_and_never_ends() {
    let mut strip = switching();
    strip.tick(0.0, true, &[]);
    strip.land(Landing::default());
    assert_eq!(strip.tick(0.1, true, &[]), Tick::Stays(Some(0.3)));
    assert_eq!(strip.tick(0.3, true, &[]), Tick::Stays(None));
    assert_eq!(strip.tick(9.0, true, &[]), Tick::Stays(None));
    assert!(matches!(strip.shown(), Shown::Working(_)));
    let toast = Finish::Toast("Switched to Review".into());
    assert_eq!(strip.tick(9.1, false, &[]), Tick::Ends(toast));
}
