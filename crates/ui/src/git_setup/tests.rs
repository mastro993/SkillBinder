use super::{Action, Actions, CHECK_EVERY, GitFacts, GitSetup, Status, Waiting};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::{AppError, GitInstall, Onboarding, OnboardingStep, StepStatus};

fn facts(install: &GitInstall) -> GitFacts<'_> {
    GitFacts {
        found: None,
        outdated: None,
        install,
        failed: false,
    }
}

#[test]
fn install_starts_the_installer_again_while_download_and_copy_wait_only_when_idle() {
    let cases = [
        (None, Action::Install, Some(Waiting::Installer)),
        (
            Some(Waiting::Installer),
            Action::Install,
            Some(Waiting::Installer),
        ),
        (
            Some(Waiting::Check),
            Action::Install,
            Some(Waiting::Installer),
        ),
        (None, Action::Download, Some(Waiting::Check)),
        (None, Action::Copy, Some(Waiting::Check)),
        (
            Some(Waiting::Installer),
            Action::Download,
            Some(Waiting::Installer),
        ),
        (
            Some(Waiting::Installer),
            Action::Copy,
            Some(Waiting::Installer),
        ),
    ];
    for (waiting, action, expected) in cases {
        let mut setup = GitSetup {
            waiting,
            ..GitSetup::default()
        };
        setup.act(action);
        assert_eq!(setup.waiting, expected, "{waiting:?} then {action:?}");
    }
}

#[test]
fn the_status_line_follows_what_the_app_waits_on_and_what_it_found() {
    let apple = GitInstall::AppleInstaller;
    let winget = GitInstall::Winget;
    let failed = GitFacts {
        failed: true,
        ..facts(&winget)
    };
    let outdated = GitFacts {
        outdated: Some("2.30.1"),
        ..facts(&apple)
    };
    let found = GitFacts {
        found: Some("2.47.1"),
        ..outdated
    };
    let cases = [
        (facts(&apple), None, None),
        (
            facts(&apple),
            Some(Waiting::Installer),
            Some(Status::Waiting("Finish in Apple's installer.")),
        ),
        (
            facts(&winget),
            Some(Waiting::Installer),
            Some(Status::Waiting("Installing Git…")),
        ),
        (
            facts(&apple),
            Some(Waiting::Check),
            Some(Status::Waiting("Checking for Git…")),
        ),
        // winget's failure ends its wait; Download Git after it waits on the check.
        (failed, Some(Waiting::Installer), Some(Status::Failed)),
        (failed, None, Some(Status::Failed)),
        (
            failed,
            Some(Waiting::Check),
            Some(Status::Waiting("Checking for Git…")),
        ),
        (outdated, None, Some(Status::TooOld("2.30.1".into()))),
        (
            outdated,
            Some(Waiting::Installer),
            Some(Status::Waiting("Finish in Apple's installer.")),
        ),
        (
            found,
            Some(Waiting::Installer),
            Some(Status::Ready("2.47.1".into())),
        ),
    ];
    for (facts, waiting, expected) in cases {
        assert_eq!(facts.status(waiting), expected, "{facts:?} {waiting:?}");
    }
}

#[test]
fn the_status_lines_read_as_designed() {
    let cases = [
        (Status::Waiting("Installing Git…"), "Installing Git…"),
        (Status::Failed, "Couldn't install with winget."),
        (Status::Ready("2.47.1".into()), "Git 2.47.1 is ready"),
        (
            Status::TooOld("2.30.1".into()),
            "Git 2.30.1 is too old. SkillBinder needs 2.39 or newer.",
        ),
    ];
    for (status, text) in cases {
        assert_eq!(status.text(), text);
    }
}

#[test]
fn a_git_too_old_titles_the_step_update_git() {
    let apple = GitInstall::AppleInstaller;
    assert_eq!(facts(&apple).title(), "Install Git");
    let outdated = GitFacts {
        outdated: Some("2.30.1"),
        ..facts(&apple)
    };
    assert_eq!(outdated.title(), "Update Git");
}

#[test]
fn each_offer_shows_its_actions() {
    let command = GitInstall::Command("sudo apt install git".into());
    let install = Actions {
        install: true,
        command: None,
        download_primary: false,
    };
    let download = Actions {
        install: false,
        command: None,
        download_primary: true,
    };
    let cases = [
        (GitInstall::AppleInstaller, false, install),
        (GitInstall::Winget, false, install),
        (GitInstall::Winget, true, download),
        (GitInstall::DownloadOnly, false, download),
    ];
    for (offer, failed, expected) in cases {
        let facts = GitFacts {
            failed,
            ..facts(&offer)
        };
        assert_eq!(facts.actions(), expected, "{offer:?} failed {failed}");
    }
    assert_eq!(
        facts(&command).actions(),
        Actions {
            install: false,
            command: Some("sudo apt install git"),
            download_primary: false,
        }
    );
}

/// The app on onboarding's Git step.
fn waiting_for_git() -> World {
    let mut snapshot = Fixture::new().build();
    snapshot.bootstrap.onboarding = Onboarding {
        steps: vec![StepStatus {
            step: OnboardingStep::Git,
            done: false,
        }],
        finished: false,
    };
    World::showing(snapshot)
}

fn next_check(world: &World) -> Option<f64> {
    let window = world.rt.state.window.as_ref();
    window.and_then(|window| window.git.next_check)
}

#[test]
fn the_app_checks_every_3_seconds_while_the_git_step_shows_and_none_is_found() {
    let mut world = waiting_for_git();
    let Some(first) = next_check(&world) else {
        panic!("the step checks from the start");
    };
    let start = first - CHECK_EVERY.as_secs_f64();
    assert!(start <= world.rt.clock());
    world.pass(2.9);
    assert_eq!(next_check(&world), Some(first), "not yet");
    world.pass(0.3);
    let Some(second) = next_check(&world) else {
        panic!("it goes on checking");
    };
    assert!(second - first >= CHECK_EVERY.as_secs_f64(), "3 seconds on");

    let mut found = (*world.rt.state.snapshot).clone();
    found.bootstrap.git_version = Some("2.47.1".to_owned());
    world.publish(found);
    assert_eq!(next_check(&world), None, "found, it stops");
}

#[test]
fn an_installer_that_cannot_start_ends_the_wait() {
    let mut world = waiting_for_git();
    let waiting = |world: &World| {
        let window = world.rt.state.window.as_ref();
        window.and_then(|window| window.git.waiting)
    };
    world.rt.update(|s, _| {
        if let Some(window) = &mut s.window {
            window.git.act(Action::Install);
        }
    });
    world.frame();
    assert_eq!(waiting(&world), Some(Waiting::Installer));
    let refused = AppError::validation("The Git installer could not start.");
    world
        .rt
        .update(move |s, _| super::flow::could_not_start(s, refused));
    world.frame();
    assert_eq!(waiting(&world), None);
    assert!(world.shows("global-error"));
}
