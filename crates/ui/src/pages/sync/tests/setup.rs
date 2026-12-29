//! Not connected's column, and the one without Git.

use super::*;
use crate::state::Route;
use skillbinder_proto::GitInstall;

fn not_connected() -> AppSnapshot {
    let mut snapshot = connected(SyncState::NotConfigured);
    snapshot.sync.remote = None;
    snapshot
}

#[test]
fn it_takes_a_url_and_a_branch_and_connects_them() {
    let mut world = sync(not_connected());
    assert_eq!(
        text(&world, "sync-setup-title").as_deref(),
        Some("Sync your library between computers")
    );
    assert!(!world.shows("sync-status") && !world.shows("sync-more"));
    for (key, name) in [
        ("sync-remote-url", "Remote URL"),
        ("sync-remote-branch", "Branch"),
    ] {
        assert!(labeled(&world, key, name), "{name}");
    }
    assert!(world.shows_text("main"), "the branch starts as main");
    click(&mut world, "sync-connect");
    assert!(world.disabled("sync-connect"), "while it connects");
    let locked = |world: &World| field(world, "sync-remote-url", |e| e.disabled);
    assert!(locked(&world));
    world.until("the engine answers", |rt| rt.state.gate.attempt.is_none());
    assert!(world.shows("global-error"), "without a URL it is refused");
    assert!(!world.disabled("sync-connect") && !locked(&world));
}

#[test]
fn a_disconnected_remote_is_offered_to_connect_again() {
    let mut world = sync(connected(SyncState::Synced));
    world.publish(not_connected());
    assert!(world.shows_text("git@github.com:ada/skills.git"));
    assert!(world.shows("sync-connect"));
}

#[test]
fn without_git_it_offers_the_systems_way_to_get_it_and_waits_for_it() {
    let mut missing = connected(SyncState::Synced);
    missing.bootstrap.git_version = None;
    missing.bootstrap.git_install = GitInstall::AppleInstaller;
    let world = sync(missing.clone());
    assert_eq!(
        text(&world, "sync-setup-title").as_deref(),
        Some("Sync needs Git")
    );
    assert!(world.shows("git-install") && world.shows("sync-check-git"));
    assert!(!world.shows("sync-status"));

    missing.bootstrap.git_install = GitInstall::DownloadOnly;
    let mut world = sync(missing.clone());
    click(&mut world, "git-download");
    world.frame();
    assert_eq!(
        text(&world, "sync-git-status").as_deref(),
        Some("Checking for Git…")
    );
    missing.bootstrap.git_version = Some("2.47.1".to_owned());
    world.publish(missing);
    world.frame();
    assert_eq!(
        text(&world, "toast-message").as_deref(),
        Some("Git 2.47.1 is ready")
    );
    assert!(world.shows("sync-status"));
    let route = world.rt.state.window.as_ref().map(|w| w.nav.route());
    assert_eq!(route, Some(&Route::Sync));
}
