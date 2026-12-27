use super::{Line, installed_command, installs_to, landed};
use crate::onboarding::offers::{Install, Read};
use crate::onboarding::tests::{at, heading, step};
use crate::onboarding::{Held, Until, edit, shown};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::OnboardingStep::{Agents, CommandLine, Import};
use skillbinder_proto::{AppError, AppResult, AppSnapshot, CommandLineState, CommandLineStatus};
use std::path::PathBuf;

const TITLE: &str = "Use SkillBinder from your terminal";

fn status(state: CommandLineState) -> CommandLineStatus {
    CommandLineStatus {
        state,
        path: PathBuf::from("/usr/local/bin/skillbinder"),
    }
}

/// The step, `settled` or not.
fn steps(settled: bool) -> AppSnapshot {
    at(
        Fixture::new(),
        &[(Agents, true), (CommandLine, settled), (Import, false)],
    )
}

/// The step showing, with the command not installed whatever this computer's says.
fn offering(settled: bool) -> World {
    let mut world = World::showing(steps(settled));
    world.frame();
    if settled {
        world.rt.click("onboarding-back");
        world.frame();
    }
    world.until("the command's state is read", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|w| w.onboarding.offers.command.known().is_some())
    });
    world.rt.update(|s, _| {
        let missing = status(CommandLineState::NotInstalled);
        edit(s, |frame| frame.offers.command = Read::Known(missing));
    });
    world.frame();
    world
}

/// Lands Install with `result`, the frame held as it is while Install runs.
fn install(world: &mut World, result: AppResult<CommandLineStatus>) {
    world.rt.update(|s, _| {
        let held = shown(s).filter(|place| !place.settled());
        edit(s, |frame| {
            frame.offers.install = Install::Running;
            let until = Until::Told;
            frame.held = held.map(|place| Held { place, until });
        });
    });
    world.frame();
    assert!(world.shows("onboarding-command-line"));
    world.rt.update(move |s, _| installed_command(s, result));
    world.frame();
}

fn line(world: &World) -> Option<String> {
    world.text_of("onboarding-command-line")
}

#[test]
fn the_line_follows_install_then_the_commands_state() {
    let failed = Install::Failed("Couldn't install `skillbinder`: denied".to_owned());
    assert_eq!(
        Line::of(&failed, Some(CommandLineState::NotInstalled)),
        Line::Failed("Couldn't install `skillbinder`: denied".to_owned())
    );
    let running = match cfg!(target_os = "macos") {
        true => "Enter your password in the macOS prompt.",
        false => "Installing…",
    };
    assert_eq!(Line::of(&Install::Running, None), Line::Working(running));
    let ready = Line::of(&Install::Idle, Some(CommandLineState::Installed));
    assert!(matches!(ready, Line::Ready(line) if line.starts_with("skillbinder is ready")));
    assert_eq!(
        Line::of(&Install::Idle, Some(CommandLineState::NotOnPath)),
        Line::OffPath
    );
    for state in [None, Some(CommandLineState::NotInstalled)] {
        assert_eq!(Line::of(&Install::Idle, state), Line::Place, "{state:?}");
    }
}

#[test]
fn only_a_command_in_place_has_landed() {
    assert!(landed(&status(CommandLineState::Installed)));
    assert!(landed(&status(CommandLineState::NotOnPath)));
    assert!(!landed(&status(CommandLineState::NotInstalled)));
    assert!(!landed(&status(CommandLineState::OtherApp)));
}

#[test]
fn it_offers_the_command_with_its_example_and_where_install_puts_it() {
    let world = offering(false);
    assert_eq!(heading(&world), step(2, 3, TITLE));
    assert_eq!(
        world.text_of("onboarding-command-example").as_deref(),
        Some("$ skillbinder preset activate Work")
    );
    assert_eq!(
        world.text_of("onboarding-command-place").as_deref(),
        Some(installs_to())
    );
    for key in ["onboarding-skip-command", "onboarding-install-command"] {
        assert!(world.shows(key) && !world.disabled(key), "{key}");
    }
}

#[test]
fn a_refused_install_says_why_on_the_step_and_offers_try_again() {
    // The engine of a test world runs outside Applications, so it refuses Install.
    let mut world = offering(false);
    world.rt.click("onboarding-install-command");
    world.frame();
    for key in ["onboarding-back", "onboarding-skip-command"] {
        assert!(world.disabled(key), "{key} waits for Install");
    }
    world.until("Install returns", |rt| rt.state.gate.attempt.is_none());
    world.frame();
    assert_eq!(
        line(&world).as_deref(),
        Some("SkillBinder can't install `skillbinder` here.")
    );
    assert!(!world.shows("global-error"), "the step says it");
    assert_eq!(
        world.name_of("onboarding-install-command").as_deref(),
        Some("Try again")
    );
    assert!(!world.disabled("onboarding-skip-command"));
}

#[test]
fn installed_it_says_so_for_a_moment_then_moves_on() {
    let mut world = offering(false);
    install(&mut world, Ok(status(CommandLineState::Installed)));
    // Settled, the engine moves on at once, but the frame stays.
    world.publish(steps(true));
    assert_eq!(heading(&world), step(2, 3, TITLE));
    assert!(line(&world).is_some_and(|line| line.starts_with("skillbinder is ready")));
    assert!(!world.shows("onboarding-install-command"));
    assert!(world.disabled("onboarding-back"));
    world.pass(1.2);
    assert_eq!(heading(&world), step(3, 3, "Import your skills"));
}

#[test]
fn off_the_path_it_shows_the_line_to_add_and_waits_for_continue() {
    let mut world = offering(false);
    install(&mut world, Ok(status(CommandLineState::NotOnPath)));
    world.publish(steps(true));
    assert_eq!(
        line(&world).as_deref(),
        Some("Add ~/.local/bin to your PATH:")
    );
    assert!(world.shows("onboarding-command-export-copy"));
    world.pass(2.0);
    assert_eq!(heading(&world), step(2, 3, TITLE), "it waits");
    world.rt.click("onboarding-command-continue");
    world.frame();
    assert_eq!(heading(&world), step(3, 3, "Import your skills"));
}

#[test]
fn cancelling_the_password_prompt_leaves_the_step_as_it_was() {
    let mut world = offering(false);
    install(&mut world, Ok(status(CommandLineState::NotInstalled)));
    assert_eq!(line(&world), None);
    assert!(world.shows("onboarding-command-place"));
    for key in ["onboarding-back", "onboarding-install-command"] {
        assert!(!world.disabled(key), "{key}");
    }
}

#[test]
fn gone_back_to_install_stays_offered_and_the_frames_continue_leads_on() {
    let mut world = offering(true);
    assert_eq!(heading(&world), step(2, 3, TITLE));
    assert!(!world.shows("onboarding-skip-command"));
    assert!(world.shows("onboarding-install-command"));
    install(&mut world, Err(AppError::validation("denied")));
    assert_eq!(line(&world).as_deref(), Some("denied"));
    install(&mut world, Ok(status(CommandLineState::Installed)));
    world.pass(1.5);
    assert_eq!(heading(&world), step(2, 3, TITLE), "it stays");
    world.rt.click("onboarding-continue");
    world.frame();
    assert_eq!(heading(&world), step(3, 3, "Import your skills"));
}
