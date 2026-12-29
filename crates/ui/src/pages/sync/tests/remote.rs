//! The page over a real remote and the engine's own Git.

use super::super::synchronize;
use super::*;
use rune::Key;
use skillbinder_proto::SyncAction;

/// A branch no world has checked out, so another world may push to it.
const SHARED: &str = "shared";

/// The `file` URL of `world`'s library, whose repository another world syncs with.
fn url(world: &World) -> String {
    let path = &world.rt.state.snapshot.bootstrap.library_path;
    let path = path.replace('\\', "/");
    format!("file:///{}", path.trim_start_matches('/'))
}

fn type_in(world: &mut World, field: &str, text: &str) {
    world.rt.update({
        let field = field.to_owned();
        move |_, tx| tx.focus(field, true)
    });
    world.frame();
    world.press(Key::End);
    for _ in 0..80 {
        world.press(Key::Backspace);
    }
    world.press(Key::Text(text.to_owned()));
}

/// A world connected to `remote`'s library through the setup column.
fn joined(remote: &World) -> World {
    let mut world = World::live();
    world.until("Git is found", |rt| {
        rt.state.snapshot.bootstrap.git_version.is_some()
    });
    click(&mut world, "nav-sync");
    let url = url(remote);
    type_in(&mut world, "sync-remote-url", &url);
    type_in(&mut world, "sync-remote-branch", SHARED);
    click(&mut world, "sync-connect");
    world.until("the remote is connected", |rt| {
        rt.state.gate.attempt.is_none() && rt.state.snapshot.sync.remote.is_some()
    });
    world
}

fn toast(world: &World) -> Option<String> {
    text(world, "toast-message")
}

#[test]
fn it_connects_checks_renames_changes_branch_and_disconnects() {
    let remote = World::live();
    let mut world = joined(&remote);
    assert!(world.shows("sync-status") && !world.shows("sync-setup"));
    assert_eq!(text(&world, "sync-branch").as_deref(), Some(SHARED));

    click(&mut world, "sync-check");
    world.until("the check returns", |rt| rt.state.gate.attempt.is_none());
    assert!(!world.shows("global-error") && toast(&world).is_none());

    choose(&mut world, "sync-rename-device");
    type_in(&mut world, "sync-dialog-field", "Desk");
    click(&mut world, "sync-dialog-confirm");
    world.until("the device is renamed", |rt| {
        rt.state.gate.attempt.is_none()
    });
    assert!(!world.shows("sync-dialog-field"));
    assert_eq!(text(&world, "sync-device").as_deref(), Some("Desk"));

    choose(&mut world, "sync-change-branch");
    type_in(&mut world, "sync-dialog-field", "other");
    click(&mut world, "sync-dialog-confirm");
    world.until("the branch changes", |rt| rt.state.gate.attempt.is_none());
    assert_eq!(text(&world, "sync-branch").as_deref(), Some("other"));

    choose(&mut world, "sync-disconnect");
    click(&mut world, "sync-dialog-confirm");
    world.until("the remote is gone", |rt| {
        rt.state.gate.attempt.is_none() && rt.state.snapshot.sync.remote.is_none()
    });
    assert!(!world.shows("sync-dialog-confirm") && world.shows("sync-connect"));
    assert!(world.shows_text(&url(&remote)), "to connect it again");
}

#[test]
fn push_pull_and_sync_end_with_a_toast_naming_the_remote() {
    let remote = World::live();
    let mut world = joined(&remote);
    let sync = &world.rt.state.snapshot.sync;
    let address = sync.remote.as_ref().map(RemoteConfig::address);
    let address = address.unwrap_or_default();
    for (action, done) in [
        (SyncAction::Push, "Pushed to"),
        (SyncAction::Pull, "Pulled from"),
        (SyncAction::Sync, "Synced with"),
    ] {
        world.rt.update(move |s, _| {
            assert!(synchronize(s, action, |_, _| {}));
        });
        world.until("it returns", |rt| rt.state.gate.attempt.is_none());
        let expected = format!("{done} {address}");
        assert_eq!(toast(&world), Some(expected), "{action:?}");
    }
}

#[test]
fn a_check_that_fails_shows_unreachable_with_no_error_and_offers_try_again() {
    let mut world = joined(&World::live());
    // The remote's world is gone, and its library with it.
    click(&mut world, "sync-check");
    world.until("the check fails", |rt| {
        rt.state.gate.attempt.is_none() && rt.state.snapshot.sync.last_error.is_some()
    });
    assert_eq!(
        text(&world, "sync-title").as_deref(),
        Some("Can't reach the remote")
    );
    assert!(!world.shows("global-error") && toast(&world).is_none());
    assert_eq!(world.name_of("sync-check").as_deref(), Some("Try again"));
}
