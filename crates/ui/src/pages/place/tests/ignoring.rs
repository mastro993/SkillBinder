//! Ignore and Stop ignoring on a found skill's row, and what refuses them.

use super::super::ignoring::stopped;
use super::{ATLAS, CLAUDE, click, entries, go, on, segments};
use crate::activity::{Activity, Landing};
use crate::snapshot_query::fixture::places;
use crate::strip;
use crate::testing::World;
use skillbinder_proto::{AppResult, AppSnapshot, SyncAction};

const IGNORE: &str = "found-ignore-component-patterns";
const STOP: &str = "found-stop-ignoring-legacy-lint";

/// atlas-web's page once `ignored` is what the engine keeps ignored.
pub(super) fn ignoring(ignored: &[&str]) -> AppSnapshot {
    let mut snapshot = places().build();
    let entry = |slug: &&str| ((*slug).to_owned(), (*slug).to_owned());
    snapshot.ignored = ignored.iter().map(entry).collect();
    snapshot
}

/// Lands the save that runs, after which the engine shows `snapshot`.
pub(super) fn land(world: &mut World, snapshot: AppSnapshot) {
    assert!(world.rt.state.gate.attempt.is_some(), "it saves at once");
    world.rt.update(|s, _| s.gate.attempt = None);
    world.publish(snapshot);
}

#[test]
fn ignore_moves_a_found_skill_to_ignored_and_stop_ignoring_brings_it_back() {
    let mut world = on(ignoring(&["legacy-lint"]), ATLAS);
    let listed = entries(&world);
    assert_eq!(segments(&world), ["3", "1", "1", "1"]);
    let help = world.help_of(IGNORE);
    let says = "Ignore everywhere: never offered for import";
    assert_eq!(help.as_deref(), Some(says));
    click(&mut world, IGNORE);
    let both = ["component-patterns", "legacy-lint"];
    land(&mut world, ignoring(&both));
    assert_eq!(entries(&world), listed, "it keeps its place");
    assert_eq!(segments(&world), ["3", "1", "0", "2"]);
    assert!(!world.shows("toast"), "Stop ignoring is the undo");
    let stop = "Stop ignoring component-patterns";
    assert!(world.rt.find_by_role("button", stop).is_ok());
    click(&mut world, "found-stop-ignoring-component-patterns");
    let key = "component-patterns".to_owned();
    world.rt.update(|s, _| stopped(s, &Ok(()), key));
    land(&mut world, ignoring(&["legacy-lint"]));
    assert_eq!(segments(&world), ["3", "1", "1", "1"]);
    assert!(world.shows("flash-0"), "the row brought back flashes");
    go(&mut world, CLAUDE);
    go(&mut world, ATLAS);
    assert!(!world.shows("flash-0"), "once");
}

/// Whether both buttons on atlas-web's page are inactive and a press on them saves nothing.
fn refuses(world: &mut World) -> bool {
    let before = segments(world);
    let inactive = [IGNORE, STOP].map(|key| {
        let inactive = world.has_state(key, "disabled");
        click(world, key);
        inactive
    });
    let saving = world.rt.state.gate.attempt.is_some();
    inactive == [true, true] && !saving && segments(world) == before
}

#[test]
fn both_are_refused_while_sync_a_blocking_change_or_update_all_runs() {
    let mut world = on(places().build(), ATLAS);
    assert!(!world.has_state(IGNORE, "disabled") && !world.has_state(STOP, "disabled"));
    let mut syncing = places().build();
    syncing.syncing = Some(SyncAction::Push);
    world.publish(syncing);
    assert!(refuses(&mut world), "Sync");
    let mut updating = places().build();
    updating.updating = Some((0, 2));
    world.publish(updating);
    assert!(refuses(&mut world), "Update all");
    world.publish(places().build());
    assert!(!world.has_state(IGNORE, "disabled"));
    let importing = Activity::Importing { skills: 1 };
    let never = std::future::pending::<AppResult<Landing>>();
    world
        .rt
        .update(move |s, _| strip::block(s, importing, never, |_, _| {}));
    world.frame();
    let listed = segments(&world);
    click(&mut world, IGNORE);
    assert!(world.rt.state.gate.attempt.is_none(), "an import");
    assert_eq!(segments(&world), listed);
}

#[test]
fn a_rows_buttons_show_while_it_is_hovered_or_holds_the_focus() {
    let mut world = on(places().build(), ATLAS);
    let shown = |world: &World, key: &str| {
        let elements = world.rt.elements();
        let button = elements.iter().find(|e| e.key.as_deref() == Some(key));
        button.is_some_and(|button| button.opacity > 0.0)
    };
    assert!(!shown(&world, IGNORE) && !shown(&world, STOP));
    let Some((x, y)) = world.rt.find("found-row-component-patterns") else {
        panic!("the row shows");
    };
    world.rt.pointer_move(x, y);
    world.pass(0.5);
    assert!(shown(&world, IGNORE) && !shown(&world, STOP));
}
