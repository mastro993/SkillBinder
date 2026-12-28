//! The Git row: its version, or how to get it, and the wait until it is found.

use super::settings;
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::{AppSnapshot, GitInstall};

fn missing(install: GitInstall) -> AppSnapshot {
    let mut snapshot = Fixture::new().build();
    snapshot.bootstrap.git_install = install;
    snapshot
}

fn detail(world: &World) -> Option<String> {
    world.text_of("settings-git-row-detail")
}

#[test]
fn found_it_is_a_fact_and_missing_the_row_offers_the_systems_way_to_get_it() {
    let mut snapshot = missing(GitInstall::AppleInstaller);
    let world = settings(snapshot.clone());
    assert_eq!(
        detail(&world).as_deref(),
        Some("Sync and skill updates need Git 2.39 or newer.")
    );
    assert!(world.shows("git-install") && !world.shows("git-download"));

    snapshot.bootstrap.outdated_git = Some("2.30.1".to_owned());
    let world = settings(snapshot.clone());
    assert_eq!(
        world.text_of("settings-git-line").as_deref(),
        Some("Git 2.30.1 is too old. SkillBinder needs 2.39 or newer.")
    );

    snapshot.bootstrap.git_version = Some("2.47.1".to_owned());
    let world = settings(snapshot);
    assert_eq!(world.text_of("settings-git").as_deref(), Some("2.47.1"));
    assert_eq!(
        detail(&world).as_deref(),
        Some("Syncs your library and updates skills from their sources.")
    );
    assert!(!world.shows("git-install"));

    let command = GitInstall::Command("sudo apt install git".to_owned());
    let world = settings(missing(command));
    assert!(world.shows("git-command-copy"));
    assert!(!world.shows("git-install") && !world.shows("git-download"));
}

#[test]
fn after_download_settings_checks_until_git_is_found_and_then_says_so() {
    let mut world = settings(missing(GitInstall::DownloadOnly));
    let checks = |world: &World| {
        let window = world.rt.state.window.as_ref();
        window.is_some_and(|window| window.git.checks())
    };
    assert!(!checks(&world), "nothing waits on Git yet");
    world.rt.click("git-download");
    world.frame();
    assert_eq!(
        world.rt.take_url_requests(),
        ["https://git-scm.com/downloads"]
    );
    world.frame();
    assert_eq!(
        world.text_of("settings-git-line").as_deref(),
        Some("Checking for Git…")
    );
    assert!(checks(&world));
    world.rt.click("nav-library");
    world.pass(0.1);
    assert!(!checks(&world), "elsewhere it stops");
    world.rt.click("nav-settings");
    world.pass(0.1);
    assert!(checks(&world), "and Settings resumes it");

    let mut found = missing(GitInstall::DownloadOnly);
    found.bootstrap.git_version = Some("2.47.1".to_owned());
    world.publish(found);
    world.frame();
    assert_eq!(
        world.text_of("toast-message").as_deref(),
        Some("Git 2.47.1 is ready")
    );
    assert!(!checks(&world));
}
