//! Settings › General › Command line tool (command line spec's Settings table, ADR 0024): whether
//! `skillbinder` works in a new terminal, with Install, Repair, or Uninstall at the row's end. The
//! row reads the state when Settings opens and after each action; Install's toast says how to
//! start using it, and a failure's toast says what failed, leaving the row as it was.

#[cfg(test)]
mod tests;

use super::catalog::{SettingRow, button};
use super::{SettingsPage, page};
use crate::copied;
use crate::short_work::ask;
use crate::state::State;
use crate::toasts;
use rune::machine::Attempt;
use rune_kit::{ButtonVariant, Kit};
use skillbinder_proto::{AppResult, CannotInstallCommand, CommandLineState, CommandLineStatus};

/// The line while nothing has been read, and while nothing is installed.
const INVITE: &str = "Run SkillBinder from a terminal as skillbinder.";
/// The line to add to a shell profile while `~/.local/bin` is off the PATH.
pub(crate) const EXPORT: &str = r#"export PATH="$HOME/.local/bin:$PATH""#;
/// What else a search finds the row by, besides its title and line.
const KEYWORDS: &[&str] = &["terminal", "cli", "path", "shell", "skillbinder"];

/// What the row knows: the state read last, the newest read, and the action that runs. An answer
/// to neither changes nothing.
#[derive(Default)]
pub(super) struct CommandLine {
    status: Option<CommandLineStatus>,
    reading: Option<Attempt>,
    changing: Option<Attempt>,
}

impl CommandLine {
    pub(super) fn status(&self) -> Option<&CommandLineStatus> {
        self.status.as_ref()
    }

    /// Whether Install, Repair, or Uninstall runs.
    pub(super) fn changes(&self) -> bool {
        self.changing.is_some()
    }
}

/// Whether an install put the command in place, though on Linux perhaps off the PATH. Cancelling
/// the administrator prompt leaves it as it was.
pub(crate) fn in_place(status: &CommandLineStatus) -> bool {
    matches!(
        status.state,
        CommandLineState::Installed | CommandLineState::NotOnPath
    )
}

/// The row's control.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Control {
    Install,
    Repair,
    Uninstall,
    /// Muted "Homebrew": `brew` owns the link.
    Homebrew,
    None,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    Install,
    Uninstall,
}

/// The row's line and control for `status`.
fn row(status: &CommandLineStatus) -> (String, Control) {
    let folder = status.path.parent().unwrap_or(&status.path).display();
    match status.state {
        CommandLineState::NotInstalled => (INVITE.to_owned(), Control::Install),
        CommandLineState::Installed => (format!("skillbinder in {folder}"), Control::Uninstall),
        CommandLineState::Homebrew => (format!("skillbinder in {folder}"), Control::Homebrew),
        CommandLineState::OtherApp => (
            "skillbinder opens another copy of SkillBinder.".to_owned(),
            Control::Repair,
        ),
        CommandLineState::NotOnPath => (
            "Add ~/.local/bin to your PATH:".to_owned(),
            Control::Uninstall,
        ),
        CommandLineState::InTheWay => (
            format!("Another skillbinder is in {folder}."),
            Control::None,
        ),
        CommandLineState::CannotInstall(reason) => {
            let line = match reason {
                CannotInstallCommand::OutsideApplications => {
                    "Move SkillBinder to Applications to install it."
                }
                CannotInstallCommand::NotSetUp => {
                    "Install SkillBinder with its setup program to add it."
                }
                CannotInstallCommand::NotAppImage => "Run SkillBinder as its AppImage to add it.",
            };
            (line.to_owned(), Control::None)
        }
    }
}

/// Install's toast: on Windows only terminals opened afterwards see the PATH.
fn installed_toast() -> &'static str {
    match cfg!(windows) {
        true => "Open a new terminal to use skillbinder.",
        false => "skillbinder is installed.",
    }
}

pub(super) fn setting(s: &State, page: &SettingsPage, k: &Kit) -> SettingRow {
    let setting =
        SettingRow::new("settings-command-line-row", "Command line tool").keywords(KEYWORDS);
    let Some(status) = page.command_line.status() else {
        return setting.detail(INVITE);
    };
    let (line, control) = row(status);
    let off_path = status.state == CommandLineState::NotOnPath;
    let export = off_path.then(|| {
        let key = "settings-command-line-export";
        copied::command(s, key, EXPORT, |_: &mut State| {}, k)
    });
    let setting = setting.detail(line).under(export);
    let (name, label, asked) = match control {
        Control::Install => ("install", "Install", Change::Install),
        Control::Repair => ("repair", "Repair", Change::Install),
        Control::Uninstall => ("uninstall", "Uninstall", Change::Uninstall),
        Control::Homebrew => return setting.fact("settings-command-line-homebrew", "Homebrew"),
        Control::None => return setting,
    };
    let key = format!("settings-command-line-{name}");
    let (variant, inactive) = (ButtonVariant::Neutral, page.changing_command());
    let press = move |s: &mut State, _: &mut _| change(s, asked);
    setting.control(button(label, key, variant, inactive, press, k))
}

/// Reads the row's state again, as Settings opens and after an action that may have changed it. A
/// running action of the row's own brings the state itself.
pub(super) fn read(s: &mut State) {
    let attempt = s.attempts.next();
    let Some(shown) = page(s).filter(|page| !page.command_line.changes()) else {
        return;
    };
    shown.command_line.reading = Some(attempt);
    let client = s.svc.client.clone();
    let reading = async move { client.command_line_status().await };
    ask(s, reading, move |s, status, _| {
        let row = page(s).map(|page| &mut page.command_line);
        if let Some(row) = row.filter(|row| row.reading == Some(attempt)) {
            row.reading = None;
            row.status = status.ok().or(row.status.take());
        }
    });
}

/// Runs Install, Repair, or Uninstall, unless an action that may touch the command runs. The
/// state read before it no longer lands.
fn change(s: &mut State, change: Change) {
    let attempt = s.attempts.next();
    let Some(shown) = page(s).filter(|page| !page.changing_command()) else {
        return;
    };
    shown.command_line.changing = Some(attempt);
    shown.command_line.reading = None;
    let client = s.svc.client.clone();
    let changing = async move {
        match change {
            Change::Install => client.install_command_line().await,
            Change::Uninstall => client.uninstall_command_line().await,
        }
    };
    ask(s, changing, move |s, status, _| {
        landed(s, attempt, change, status);
    });
}

/// Shows the state an action left. Cancelling the administrator prompt leaves it as it was, with
/// no toast.
fn landed(s: &mut State, attempt: Attempt, change: Change, status: AppResult<CommandLineStatus>) {
    let Some(window) = &mut s.window else {
        return;
    };
    let row = &mut window.pages.settings.command_line;
    if row.changing != Some(attempt) {
        return;
    }
    row.changing = None;
    match status {
        Ok(status) => {
            let installed = change == Change::Install && in_place(&status);
            row.status = Some(status);
            if installed {
                toasts::show(window, installed_toast().to_owned());
            }
        }
        Err(error) => toasts::fail(window, error.message),
    }
}
