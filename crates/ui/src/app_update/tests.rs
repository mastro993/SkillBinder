use super::{RestartBlocker, requested};
use crate::snapshot_query::fixture::Fixture;
use crate::state::Gate;
use crate::testing::World;
use rune::machine::Seq;
use skillbinder_proto::{AppError, InstallState, SyncAction};

#[test]
fn restart_waits_for_the_work_that_runs_and_says_which() {
    let blocker = |syncing, updating, installing: bool, busy: bool| {
        let mut snapshot = Fixture::new().build();
        snapshot.syncing = syncing;
        snapshot.updating = updating;
        if installing {
            let installs = &mut snapshot.explore.installs;
            installs.insert("catalog/skill".into(), InstallState::Installing);
        }
        let gate = Gate {
            attempt: busy.then(|| Seq::new().next()),
            ..Gate::default()
        };
        RestartBlocker::of(&snapshot, &gate).map(RestartBlocker::tooltip)
    };
    let (push, pull) = (Some(SyncAction::Push), Some(SyncAction::Pull));
    let updating = Some((1, 2));
    assert_eq!(blocker(None, None, false, false), None);
    let cases = [
        (push, updating, true, true, "Available when Push finishes"),
        (pull, None, false, false, "Available when Sync finishes"),
        (
            None,
            updating,
            true,
            true,
            "Available when Update all finishes",
        ),
        (None, None, true, true, "Available when installing finishes"),
        (
            None,
            None,
            false,
            true,
            "Available when the change finishes",
        ),
    ];
    for (syncing, updating, installing, busy, tooltip) in cases {
        let shown = blocker(syncing, updating, installing, busy);
        assert_eq!(shown, Some(tooltip));
    }
}

#[test]
fn a_refused_restart_shows_why_and_opens_the_window_to_say_it() {
    let refused = || AppError::validation("The update could not be prepared.");
    for mut world in [World::showing(Fixture::new().build()), World::background()] {
        world.rt.update(move |s, _| requested(s, Err(refused())));
        world.frame();
        assert!(world.shows("global-error"));
        assert!(world.shows_text("The update could not be prepared."));
    }
}
