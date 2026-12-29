use super::super::tests::{reads, settings};
use super::{Change, CommandLine, Control, INVITE, in_place, installed_toast, landed, row};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::{
    AppError, AppResult, CannotInstallCommand, CommandLineState, CommandLineStatus,
};
use std::path::PathBuf;

impl CommandLine {
    /// Shows `state` as read.
    pub(in crate::pages::settings) fn show(&mut self, state: CommandLineState) {
        self.reading = None;
        self.status = Some(status(state));
    }

    pub(in crate::pages::settings) fn reads(&self) -> bool {
        self.reading.is_some()
    }
}

fn status(state: CommandLineState) -> CommandLineStatus {
    CommandLineStatus {
        state,
        path: PathBuf::from("/usr/local/bin/skillbinder"),
    }
}

/// Settings with the command in `state`.
fn showing(state: CommandLineState) -> World {
    let mut world = settings(Fixture::new().build());
    reads(&mut world, state, Vec::new());
    world
}

/// Lands `change` with `result`, its button inactive while it runs.
fn land(world: &mut World, change: Change, result: AppResult<CommandLineStatus>) {
    let attempt = world.rt.state.attempts.next();
    world.rt.update(move |s, _| {
        if let Some(page) = super::page(s) {
            page.command_line.changing = Some(attempt);
        }
    });
    world.frame();
    for key in world.keys("settings-command-line-") {
        if key.ends_with("install") {
            assert!(world.disabled(&key), "{key} waits");
        }
    }
    assert!(
        world.disabled("settings-mcp-copy"),
        "two installs never overlap"
    );
    world
        .rt
        .update(move |s, _| landed(s, attempt, change, result));
    world.frame();
}

fn toast(world: &World) -> Option<String> {
    world.text_of("toast-message")
}

fn line(world: &World) -> Option<String> {
    world.text_of("settings-command-line-row-detail")
}

#[test]
fn each_state_has_the_spec_tables_line_and_control() {
    let cannot = CommandLineState::CannotInstall;
    let cases = [
        (CommandLineState::NotInstalled, INVITE, Control::Install),
        (
            CommandLineState::Installed,
            "skillbinder in /usr/local/bin",
            Control::Uninstall,
        ),
        (
            CommandLineState::Homebrew,
            "skillbinder in /usr/local/bin",
            Control::Homebrew,
        ),
        (
            CommandLineState::OtherApp,
            "skillbinder opens another copy of SkillBinder.",
            Control::Repair,
        ),
        (
            CommandLineState::NotOnPath,
            "Add ~/.local/bin to your PATH:",
            Control::Uninstall,
        ),
        (
            CommandLineState::InTheWay,
            "Another skillbinder is in /usr/local/bin.",
            Control::None,
        ),
        (
            cannot(CannotInstallCommand::OutsideApplications),
            "Move SkillBinder to Applications to install it.",
            Control::None,
        ),
        (
            cannot(CannotInstallCommand::NotSetUp),
            "Install SkillBinder with its setup program to add it.",
            Control::None,
        ),
        (
            cannot(CannotInstallCommand::NotAppImage),
            "Run SkillBinder as its AppImage to add it.",
            Control::None,
        ),
    ];
    for (state, text, control) in cases {
        let shown = row(&status(state));
        assert_eq!(shown, (text.to_owned(), control), "{state:?}");
    }
}

#[test]
fn only_a_command_in_place_counts_as_installed() {
    assert!(in_place(&status(CommandLineState::Installed)));
    assert!(in_place(&status(CommandLineState::NotOnPath)));
    assert!(!in_place(&status(CommandLineState::NotInstalled)));
    assert!(!in_place(&status(CommandLineState::OtherApp)));
}

#[test]
fn the_row_ends_in_the_control_its_state_takes() {
    let cases = [
        (CommandLineState::NotInstalled, "install", "Install"),
        (CommandLineState::OtherApp, "repair", "Repair"),
        (CommandLineState::Installed, "uninstall", "Uninstall"),
    ];
    for (state, name, label) in cases {
        let world = showing(state);
        let shown = world.name_of(&format!("settings-command-line-{name}"));
        assert_eq!(shown.as_deref(), Some(label), "{state:?}");
    }
    let world = showing(CommandLineState::Homebrew);
    let fact = world.text_of("settings-command-line-homebrew");
    assert_eq!(fact.as_deref(), Some("Homebrew"));
    let world = showing(CommandLineState::NotOnPath);
    assert!(world.shows("settings-command-line-export-copy"));
}

#[test]
fn install_asks_the_engine_whose_refusal_shows_in_a_toast_and_leaves_the_row() {
    // The engine of a test world runs outside Applications, so it refuses Install.
    let mut world = showing(CommandLineState::NotInstalled);
    world.rt.click("settings-command-line-install");
    world.frame();
    assert!(world.disabled("settings-command-line-install"));
    world.until("Install returns", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|window| window.toast.is_some())
    });
    world.frame();
    assert_eq!(
        toast(&world).as_deref(),
        Some("SkillBinder can't install `skillbinder` here.")
    );
    assert_eq!(line(&world).as_deref(), Some(INVITE));
    assert!(!world.disabled("settings-command-line-install"));
    assert!(!world.shows("global-error"), "the toast says it");
}

#[test]
fn installed_repaired_and_uninstalled_the_row_follows_and_only_install_says_so() {
    let mut world = showing(CommandLineState::NotInstalled);
    let installed = || Ok(status(CommandLineState::Installed));
    land(&mut world, Change::Install, installed());
    assert_eq!(toast(&world).as_deref(), Some(installed_toast()));
    assert!(world.shows("settings-command-line-uninstall"));
    world.pass(5.5);

    let gone = Ok(status(CommandLineState::NotInstalled));
    land(&mut world, Change::Uninstall, gone);
    assert_eq!(toast(&world), None);
    assert!(world.shows("settings-command-line-install"));

    let mut world = showing(CommandLineState::OtherApp);
    land(&mut world, Change::Install, installed());
    assert_eq!(toast(&world).as_deref(), Some(installed_toast()));
    assert!(!world.shows("settings-command-line-repair"));
}

#[test]
fn cancelling_the_administrator_prompt_leaves_the_row_with_no_toast() {
    let mut world = showing(CommandLineState::NotInstalled);
    let cancelled = Ok(status(CommandLineState::NotInstalled));
    land(&mut world, Change::Install, cancelled);
    assert_eq!(toast(&world), None);
    assert!(!world.disabled("settings-command-line-install"));
    let refused = AppError::validation("Couldn't remove `skillbinder`: denied");
    let mut world = showing(CommandLineState::Installed);
    land(&mut world, Change::Uninstall, Err(refused));
    assert_eq!(
        toast(&world).as_deref(),
        Some("Couldn't remove `skillbinder`: denied")
    );
    assert!(world.shows("settings-command-line-uninstall"), "it stays");
}

#[test]
fn an_action_that_ends_after_its_window_closed_changes_nothing() {
    let mut world = showing(CommandLineState::NotInstalled);
    let (stale, _) = (world.rt.state.attempts.next(), world.frame());
    world.rt.update(move |s, _| {
        let installed = Ok(status(CommandLineState::Installed));
        landed(s, stale, Change::Install, installed);
    });
    world.frame();
    assert_eq!(toast(&world), None);
    assert_eq!(line(&world).as_deref(), Some(INVITE));
}
