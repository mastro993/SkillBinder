//! Settings › Agents › MCP server (MCP server spec, ADR 0026, ADR 0027): a row per agent Connect
//! knows that is on this computer, with Connect, Disconnect, or where to remove it, then Other
//! agents with Copy configuration. Connect and Copy configuration install the command first when
//! it is missing; where the command can't be installed, the group shows only why. The rows are
//! read when Settings opens, when the window regains focus on it, and after each action.

#[cfg(test)]
mod tests;

use super::super::catalog::{Group, SettingRow, button, caption};
use super::super::command_line::{self, in_place};
use super::super::{SettingsPage, page};
use super::avatar;
use crate::logos::agent_logo;
use crate::short_work::ask;
use crate::state::State;
use crate::toasts;
use rune::Tx;
use rune::machine::Attempt;
use rune_kit::{ButtonVariant, Kit};
use skillbinder_proto::{
    AppResult, CannotInstallCommand, CommandLineState, CommandLineStatus, McpClient,
    McpClientState, McpClientStatus, McpConnect, mcp_configuration,
};
use std::future::Future;
use std::path::Path;

const TITLE: &str = "MCP server";
const DESCRIPTION: &str = "Let your agents use SkillBinder's tools.";
const INSTALLS: &str = "Connecting also installs the skillbinder command.";
/// What else a search finds the rows by, besides their titles, which name the agents.
const KEYWORDS: &[&str] = &["MCP", "tools"];

/// What the group knows: the agents read last, the newest read, and the action that runs. An
/// answer to neither changes nothing.
#[derive(Default)]
pub(in crate::pages::settings) struct Clients {
    known: Option<Vec<McpClientStatus>>,
    reading: Option<Attempt>,
    changing: Option<Attempt>,
}

impl Clients {
    /// Whether Connect, Disconnect, or Copy configuration's install runs.
    pub(in crate::pages::settings) fn changes(&self) -> bool {
        self.changing.is_some()
    }
}

/// An agent row's control.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Control {
    Connect,
    Disconnect,
    /// Muted: only the agent can remove its connection.
    RemoveIn(&'static str),
    None,
}

/// Why agents can't be connected: there is no stable command path to point them at.
fn unavailable(command: &CommandLineStatus) -> Option<String> {
    let reason = match command.state {
        CommandLineState::CannotInstall(CannotInstallCommand::OutsideApplications) => {
            "Move SkillBinder to Applications to connect agents."
        }
        CommandLineState::CannotInstall(CannotInstallCommand::NotSetUp) => {
            "Install SkillBinder with its setup program to connect agents."
        }
        CommandLineState::CannotInstall(CannotInstallCommand::NotAppImage) => {
            "Run SkillBinder as its AppImage to connect agents."
        }
        CommandLineState::InTheWay => {
            let folder = command.path.parent().unwrap_or(&command.path);
            return Some(format!("Another skillbinder is in {}.", folder.display()));
        }
        CommandLineState::NotInstalled
        | CommandLineState::Installed
        | CommandLineState::Homebrew
        | CommandLineState::OtherApp
        | CommandLineState::NotOnPath => return None,
    };
    Some(reason.to_owned())
}

/// The group's description, which says Connect installs the command while it is missing.
fn description(command: &CommandLineStatus) -> String {
    match command.state {
        CommandLineState::NotInstalled => format!("{DESCRIPTION} {INSTALLS}"),
        _ => DESCRIPTION.to_owned(),
    }
}

/// An agent row's line and control.
fn row(status: &McpClientStatus) -> (String, Control) {
    let client = status.client;
    match status.state {
        McpClientState::Connected if client.disconnects() => {
            ("Connected".to_owned(), Control::Disconnect)
        }
        McpClientState::Connected => ("Connected".to_owned(), Control::RemoveIn(client.name())),
        McpClientState::NotConnected => ("Not connected".to_owned(), Control::Connect),
        McpClientState::NotFound { tool } => (format!("{tool} not found"), Control::None),
    }
}

/// Connect's toast.
fn connected_toast(client: McpClient) -> String {
    let name = client.name();
    format!("{name} can use SkillBinder. Start a new {name} session to load it.")
}

/// The MCP server group, once the command's state is read.
pub(super) fn group(page: &SettingsPage, k: &Kit) -> Option<Group> {
    let command = page.command_line.status()?;
    if let Some(reason) = unavailable(command) {
        return Some(Group {
            empty: Some(caption("settings-mcp-unavailable", reason, k)),
            ..Group::titled(TITLE, Vec::new())
        });
    }
    let inactive = page.changing_command();
    let copy = |s: &mut State, tx: &mut Tx| copy_configuration(s, tx);
    let (key, variant) = ("settings-mcp-copy", ButtonVariant::Neutral);
    let other = SettingRow::new("settings-mcp-other", "Other agents")
        .detail("Add SkillBinder to any agent's MCP settings.")
        .keywords(KEYWORDS)
        .control(button(
            "Copy configuration",
            key,
            variant,
            inactive,
            copy,
            k,
        ));
    let known = page.mcp.known.iter().flatten();
    let rows = known.map(|status| setting(status, inactive, k));
    Some(Group {
        description: Some(description(command)),
        ..Group::titled(TITLE, rows.chain([other]).collect())
    })
}

fn setting(status: &McpClientStatus, inactive: bool, k: &Kit) -> SettingRow {
    let client = status.client;
    let key = format!("settings-mcp-{}", client.id());
    let (line, control) = row(status);
    let setting = SettingRow::new(key.as_str(), client.name())
        .leading(avatar(agent_logo(client.id()), k))
        .detail(line)
        .keywords(KEYWORDS);
    let variant = ButtonVariant::Neutral;
    match control {
        Control::Connect => {
            let press = move |s: &mut State, _: &mut Tx| connect(s, client);
            let key = format!("{key}-connect");
            setting.control(button("Connect", key, variant, inactive, press, k))
        }
        Control::Disconnect => {
            let press = move |s: &mut State, _: &mut Tx| disconnect(s, client);
            let key = format!("{key}-disconnect");
            setting.control(button("Disconnect", key, variant, inactive, press, k))
        }
        Control::RemoveIn(name) => {
            setting.fact(format!("{key}-remove"), format!("Remove it in {name}"))
        }
        Control::None => setting,
    }
}

/// Reads the agents again. An action that starts meanwhile drops the read, and reads them once it
/// ends.
pub(in crate::pages::settings) fn read(s: &mut State) {
    let attempt = s.attempts.next();
    let Some(shown) = page(s).filter(|page| !page.mcp.changes()) else {
        return;
    };
    shown.mcp.reading = Some(attempt);
    let client = s.svc.client.clone();
    let reading = async move { client.mcp_clients().await };
    ask(s, reading, move |s, clients, _| {
        let mcp = page(s).map(|page| &mut page.mcp);
        if let Some(mcp) = mcp.filter(|mcp| mcp.reading == Some(attempt)) {
            mcp.reading = None;
            mcp.known = clients.ok().or(mcp.known.take());
        }
    });
}

/// Runs `action`, unless one that may touch the command runs; `landed` shows its answer. The
/// agents and the command, which it may have installed, are then read again.
fn run<T: Send + 'static>(
    s: &mut State,
    action: impl Future<Output = AppResult<T>> + Send + 'static,
    landed: impl FnOnce(&mut State, AppResult<T>, &mut Tx) + Send + 'static,
) {
    let attempt = s.attempts.next();
    let Some(shown) = page(s).filter(|page| !page.changing_command()) else {
        return;
    };
    shown.mcp.changing = Some(attempt);
    shown.mcp.reading = None;
    ask(s, action, move |s, answer, tx| {
        let mcp = page(s).map(|page| &mut page.mcp);
        if let Some(mcp) = mcp.filter(|mcp| mcp.changing == Some(attempt)) {
            mcp.changing = None;
            landed(s, answer, tx);
            read(s);
            command_line::read(s);
        }
    });
}

/// Connects `target`, installing the command first when it is missing. Cursor's install link opens
/// Cursor, which asks the user; its row reads Connected once the window regains focus after they
/// accept.
fn connect(s: &mut State, target: McpClient) {
    let client = s.svc.client.clone();
    let connecting = async move { client.connect_mcp(target).await };
    run(s, connecting, move |s, connected, _| {
        show_connected(s, target, connected);
    });
}

/// Says what connecting `target` did, unless the agent asks the user itself, or the user
/// cancelled the administrator prompt, which leaves it as it was.
fn show_connected(s: &mut State, target: McpClient, connected: AppResult<McpConnect>) {
    match connected {
        Ok(McpConnect::Connected) => say(s, connected_toast(target)),
        Ok(McpConnect::Opened | McpConnect::CommandMissing) => {}
        Err(error) => fail(s, error.message),
    }
}

fn disconnect(s: &mut State, target: McpClient) {
    let client = s.svc.client.clone();
    let disconnecting = async move { client.disconnect_mcp(target).await };
    run(s, disconnecting, |s, disconnected, _| {
        if let Err(error) = disconnected {
            fail(s, error.message);
        }
    });
}

/// Copies the configuration that runs the installed command, installing it first when it is
/// missing, as Connect does, so the copied path exists.
fn copy_configuration(s: &mut State, tx: &mut Tx) {
    let command = page(s).and_then(|page| page.command_line.status().cloned());
    let Some(command) = command else {
        return;
    };
    if command.state != CommandLineState::NotInstalled {
        copied(s, &command.path, tx);
        return;
    }
    let client = s.svc.client.clone();
    let installing = async move { client.install_command_line().await };
    run(s, installing, |s, installed, tx| match installed {
        Ok(status) if in_place(&status) => copied(s, &status.path, tx),
        // Cancelling the administrator prompt leaves it as it was, with no toast.
        Ok(_) => {}
        Err(error) => fail(s, error.message),
    });
}

fn copied(s: &mut State, command: &Path, tx: &mut Tx) {
    tx.copy(mcp_configuration(command));
    say(s, "Configuration copied".to_owned());
}

fn say(s: &mut State, message: String) {
    if let Some(window) = &mut s.window {
        toasts::show(window, message);
    }
}

fn fail(s: &mut State, message: String) {
    if let Some(window) = &mut s.window {
        toasts::fail(window, message);
    }
}
