//! The Git step in each of its states (criterion 3). The engine here never installs anything:
//! what an action leads to shows as the snapshot the engine would publish.

use super::{at, heading, step};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::OnboardingStep::{Agents, Git, Import};
use skillbinder_proto::{AppSnapshot, GitInstall};

/// The Git step on a computer that installs Git as `install` says.
fn missing(install: GitInstall) -> AppSnapshot {
    let steps = [(Git, false), (Agents, false), (Import, false)];
    let mut snapshot = at(Fixture::new(), &steps);
    snapshot.bootstrap.git_install = install;
    snapshot
}

fn found() -> AppSnapshot {
    let mut snapshot = at(Fixture::new(), &[(Agents, false), (Import, false)]);
    snapshot.bootstrap.git_version = Some("2.47.1".to_owned());
    snapshot
}

fn line(world: &World) -> Option<String> {
    world.text_of("onboarding-git-line")
}

#[test]
fn it_offers_install_download_and_skip_where_the_system_installs_git() {
    for install in [GitInstall::AppleInstaller, GitInstall::Winget] {
        let mut world = World::showing(missing(install));
        world.frame();
        assert_eq!(heading(&world), step(1, 3, "Install Git"));
        let lead = world.text_of("onboarding-lead").unwrap_or_default();
        assert!(lead.starts_with("Git syncs your library between computers"));
        for key in ["git-install", "git-download", "onboarding-skip-git"] {
            assert!(world.shows(key) && !world.disabled(key), "{key}");
        }
        assert!(!world.shows("git-command"));
        assert_eq!(line(&world), None);
    }
}

#[test]
fn on_linux_the_package_command_copies_and_the_step_then_waits_for_git() {
    let command = GitInstall::Command("sudo apt install git".to_owned());
    let mut world = World::showing(missing(command));
    let clipboard = rune::clipboard::memory();
    world.rt.use_clipboard(&clipboard);
    world.frame();
    assert!(!world.shows("git-install"));
    assert_eq!(
        world.text_of("git-command-command").as_deref(),
        Some("sudo apt install git")
    );
    for key in ["git-command-copy", "onboarding-skip-git", "git-download"] {
        world.press(Key::Tab);
        assert!(world.focus_within(key), "Tab goes on to {key}");
    }
    world.rt.click("git-command-copy");
    world.frame();
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some("sudo apt install git")
    );
    assert_eq!(world.name_of("git-command-copy").as_deref(), Some("Copied"));
    assert_eq!(line(&world).as_deref(), Some("Checking for Git…"));
    world.pass(2.5);
    assert_eq!(world.name_of("git-command-copy").as_deref(), Some("Copy"));
}

#[test]
fn download_opens_gits_page_and_waits_for_git() {
    let mut world = World::showing(missing(GitInstall::DownloadOnly));
    world.frame();
    assert!(!world.shows("git-install"));
    world.rt.click("git-download");
    world.frame();
    assert_eq!(
        world.rt.take_url_requests(),
        ["https://git-scm.com/downloads"]
    );
    assert_eq!(line(&world).as_deref(), Some("Checking for Git…"));
}

#[test]
fn a_failed_winget_and_an_old_git_say_so() {
    let mut failed = missing(GitInstall::Winget);
    failed.bootstrap.git_install_failed = true;
    let mut world = World::showing(failed);
    world.frame();
    assert_eq!(
        line(&world).as_deref(),
        Some("Couldn't install with winget.")
    );
    assert!(!world.shows("git-install") && world.shows("git-download"));

    let mut old = missing(GitInstall::AppleInstaller);
    old.bootstrap.outdated_git = Some("2.30.1".to_owned());
    let mut world = World::showing(old);
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Update Git"));
    assert_eq!(
        line(&world).as_deref(),
        Some("Git 2.30.1 is too old. SkillBinder needs 2.39 or newer.")
    );
    assert!(world.shows("git-install"));
}

#[test]
fn once_git_is_found_it_says_so_for_a_moment_then_moves_on_by_itself() {
    let mut world = World::showing(missing(GitInstall::DownloadOnly));
    world.frame();
    world.rt.click("git-download");
    world.frame();
    world.publish(found());
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Install Git"), "it stays");
    assert_eq!(line(&world).as_deref(), Some("Git 2.47.1 is ready"));
    for key in ["git-download", "onboarding-skip-git"] {
        assert!(world.disabled(key), "{key} does nothing any more");
    }
    world.pass(1.2);
    assert_eq!(heading(&world), step(1, 2, "Choose your agents"));
}

#[test]
fn skipped_and_gone_back_to_continue_is_the_way_on() {
    let steps = [(Git, true), (Agents, false), (Import, false)];
    let mut snapshot = at(Fixture::new(), &steps);
    snapshot.bootstrap.git_install = GitInstall::AppleInstaller;
    let mut world = World::showing(snapshot);
    world.frame();
    world.rt.click("onboarding-back");
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Install Git"));
    assert!(world.shows("git-install") && world.shows("onboarding-continue"));
    assert!(!world.shows("onboarding-skip-git"));

    // Found while it shows, it moves on as well.
    world.publish(found());
    world.frame();
    assert_eq!(line(&world).as_deref(), Some("Git 2.47.1 is ready"));
    world.pass(1.2);
    assert_eq!(heading(&world), step(1, 2, "Choose your agents"));
}
