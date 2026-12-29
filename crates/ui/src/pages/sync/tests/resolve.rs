//! Resolve…: a side per skill before Sync.

use super::*;
use crate::state::Route;
use skillbinder_proto::Side;

fn detail(world: &World, tile: &str) -> Option<String> {
    text(world, &format!("sync-resolve-{tile}-detail"))
}

#[test]
fn it_offers_one_side_per_skill_and_syncs_only_once_each_has_one() {
    let mut world = sync(conflicted());
    click(&mut world, "sync-main");
    let intro = text(&world, "sync-resolve-intro").unwrap_or_default();
    assert!(intro.contains("MacBook Air both changed these skills"));
    assert_eq!(
        text(&world, "sync-resolve-others").as_deref(),
        Some("1 other skill changed on only one side and merges on its own.")
    );
    let names = ["local", "remote"].map(|side| world.name_of(&format!("sync-resolve-pdf-{side}")));
    let names = names.each_ref().map(|name| name.as_deref());
    assert_eq!(names, [Some("This device (Studio)"), Some(OTHER)]);
    assert_eq!(
        detail(&world, "pdf-local").as_deref(),
        Some("Updated from its source · Not pushed")
    );
    assert!(world.disabled("sync-resolve-confirm"));

    click(&mut world, "sync-resolve-pdf-local");
    assert!(world.has_state("sync-resolve-pdf-local", "checked"));
    click(&mut world, "sync-resolve-pdf-remote");
    assert!(world.has_state("sync-resolve-pdf-remote", "checked"));
    assert!(
        !world.has_state("sync-resolve-pdf-local", "checked"),
        "one side at a time"
    );
    assert!(world.disabled("sync-resolve-confirm"), "sql has none yet");
    click(&mut world, "sync-resolve-sql-local");
    assert!(!world.disabled("sync-resolve-confirm"));
    click(&mut world, "sync-resolve-confirm");
    assert!(!world.shows("sync-resolve-confirm"), "the dialog closed");
    assert!(world.rt.state.gate.attempt.is_some(), "and the Sync runs");
}

#[test]
fn choices_outlive_the_dialog_and_the_page_until_the_conflicts_change() {
    let mut world = sync(conflicted());
    click(&mut world, "sync-main");
    click(&mut world, "sync-resolve-pdf-local");
    click(&mut world, "sync-resolve-sql-local");
    click(&mut world, "sync-resolve-cancel");
    let line = |world: &World| text(world, "sync-line");
    let made = Some("Choices made · Sync to finish");
    assert_eq!(line(&world).as_deref(), made);
    assert_eq!(world.name_of("sync-main").as_deref(), Some("Sync"));
    world.rt.state.navigate(|nav| nav.go(Route::Library));
    world.frame();
    click(&mut world, "nav-sync");
    assert_eq!(line(&world).as_deref(), made);

    let mut newer = conflicted();
    newer.sync.conflicts[0].remote.version = "newer".to_owned();
    world.publish(newer);
    assert_eq!(
        line(&world).as_deref(),
        Some("Choose which version to keep")
    );
    assert_eq!(world.name_of("sync-main").as_deref(), Some("Resolve…"));
}

#[test]
fn it_closes_once_no_skill_is_changed_on_both_sides() {
    let mut world = sync(conflicted());
    click(&mut world, "sync-main");
    assert!(world.shows("sync-resolve-confirm"));
    world.publish(connected(SyncState::Synced));
    assert!(!world.shows("sync-resolve-confirm"));
}

#[test]
fn the_choices_still_count_when_a_check_fails_while_it_is_open() {
    let mut world = sync(conflicted());
    click(&mut world, "sync-main");
    let mut failed = conflicted();
    failed.sync.state = SyncState::Unreachable;
    world.publish(failed);
    click(&mut world, "sync-resolve-pdf-local");
    click(&mut world, "sync-resolve-sql-remote");
    assert!(!world.disabled("sync-resolve-confirm"));
    let choices = world.rt.state.window.as_ref().and_then(|window| {
        let sync = &world.rt.state.snapshot.sync;
        window.pages.sync.choices.answers(&sync.conflicts)
    });
    // Each goes with the versions it was made between, which the engine compares with what it
    // fetches.
    let expected = [Side::Local, Side::Remote];
    let conflicts = conflicted().sync.conflicts;
    let expected = conflicts.iter().zip(expected);
    let expected = expected.map(|(conflict, side)| (conflict.slug.clone(), conflict.keep(side)));
    assert_eq!(choices, Some(expected.collect()));
}
