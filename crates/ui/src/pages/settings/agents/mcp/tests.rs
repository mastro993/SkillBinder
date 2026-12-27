use super::super::super::tests::{reads, settings};
use super::*;
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::AppError;
use std::path::PathBuf;

impl Clients {
    /// Shows `clients` as read, once the read that opening Settings started has landed.
    pub(in crate::pages::settings) fn show(&mut self, clients: Vec<McpClientStatus>) {
        self.reading = None;
        self.known = Some(clients);
    }

    pub(in crate::pages::settings) fn is_read(&self) -> bool {
        self.known.is_some()
    }
}

fn command(state: CommandLineState) -> CommandLineStatus {
    CommandLineStatus {
        state,
        path: PathBuf::from("/usr/local/bin/skillbinder"),
    }
}

fn client(client: McpClient, state: McpClientState) -> McpClientStatus {
    McpClientStatus { client, state }
}

/// Settings' Agents tab with the command in `state` and `clients` read.
fn showing(state: CommandLineState, clients: Vec<McpClientStatus>) -> World {
    let mut world = settings(Fixture::new().build());
    world.rt.click("settings-agents-tab");
    reads(&mut world, state, clients);
    world
}

fn toast(world: &World) -> Option<String> {
    world.text_of("toast-message")
}

#[test]
fn the_group_shows_only_why_where_the_command_cant_be_installed() {
    let cannot = CommandLineState::CannotInstall;
    let cases = [
        (
            cannot(CannotInstallCommand::OutsideApplications),
            "Move SkillBinder to Applications to connect agents.",
        ),
        (
            cannot(CannotInstallCommand::NotSetUp),
            "Install SkillBinder with its setup program to connect agents.",
        ),
        (
            cannot(CannotInstallCommand::NotAppImage),
            "Run SkillBinder as its AppImage to connect agents.",
        ),
        (
            CommandLineState::InTheWay,
            "Another skillbinder is in /usr/local/bin.",
        ),
    ];
    for (state, reason) in cases {
        let world = showing(state, Vec::new());
        let shown = world.text_of("settings-mcp-unavailable");
        assert_eq!(shown.as_deref(), Some(reason));
        assert!(!world.shows("settings-mcp-copy"));
    }
}

#[test]
fn the_description_says_connecting_installs_the_missing_command() {
    assert_eq!(
        description(&command(CommandLineState::NotInstalled)),
        "Let your agents use SkillBinder's tools. Connecting also installs the skillbinder command."
    );
    let installed = description(&command(CommandLineState::Installed));
    assert_eq!(installed, DESCRIPTION);
}

#[test]
fn each_agent_has_its_line_and_control() {
    let clients = vec![
        client(McpClient::ClaudeCode, McpClientState::Connected),
        client(McpClient::Codex, McpClientState::NotConnected),
        client(McpClient::VsCode, McpClientState::NotFound { tool: "code" }),
        client(McpClient::Cursor, McpClientState::Connected),
    ];
    let world = showing(CommandLineState::Installed, clients);
    let line = |id: &str| world.text_of(&format!("settings-mcp-{id}-detail"));
    assert_eq!(line("claude-code").as_deref(), Some("Connected"));
    assert_eq!(line("codex").as_deref(), Some("Not connected"));
    assert_eq!(line("vscode").as_deref(), Some("code not found"));
    assert!(world.shows("settings-mcp-claude-code-disconnect"));
    assert!(world.shows("settings-mcp-codex-connect"));
    let remove = world.text_of("settings-mcp-cursor-remove");
    assert_eq!(remove.as_deref(), Some("Remove it in Cursor"));
}

/// The controls that wait while an action runs, so two installs never overlap.
const WAIT: [&str; 4] = [
    "settings-mcp-codex-connect",
    "settings-mcp-claude-code-disconnect",
    "settings-mcp-copy",
    "settings-command-line-uninstall",
];

/// Settings' whole page with Claude Code connected, Codex not, and the command installed.
fn connectable() -> World {
    let clients = vec![
        client(McpClient::ClaudeCode, McpClientState::Connected),
        client(McpClient::Codex, McpClientState::NotConnected),
    ];
    let mut world = showing(CommandLineState::Installed, clients);
    world.rt.click("settings-all-tab");
    world.frame();
    world
}

/// Whether both the agents and the command are read again.
fn reads_again(world: &World) -> bool {
    let window = world.rt.state.window.as_ref();
    window.is_some_and(|window| {
        let page = &window.pages.settings;
        !page.changing_command() && page.mcp.reading.is_some() && page.command_line.reads()
    })
}

#[test]
fn connect_asks_the_engine_whose_refusal_shows_in_a_toast() {
    let mut world = connectable();
    world.rt.click("settings-agents-tab");
    world.frame();
    // The test world's engine can't install the command, so it refuses before it runs anything.
    world.rt.click("settings-mcp-codex-connect");
    world.frame();
    assert!(world.disabled("settings-mcp-codex-connect"));
    world.until("Connect returns", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|window| window.toast.is_some())
    });
    world.frame();
    let refused = toast(&world);
    let expected = "SkillBinder can't install `skillbinder` here.";
    assert_eq!(refused.as_deref(), Some(expected));
}

#[test]
fn an_action_keeps_every_control_that_touches_the_command_waiting_then_reads_both_again() {
    let mut world = connectable();
    let (ends, ended) = tokio::sync::oneshot::channel::<()>();
    // Not a click on Disconnect, which would run this computer's own `claude`.
    world.rt.update(move |s, _| {
        let disconnecting = async move {
            let _ = ended.await;
            Ok(())
        };
        run(s, disconnecting, |_, _, _| {});
    });
    world.frame();
    for key in WAIT {
        assert!(world.disabled(key), "{key} waits");
    }
    let _ = ends.send(());
    world.until("the action ends", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|window| !window.pages.settings.changing_command())
    });
    assert!(reads_again(&world));
    for key in WAIT {
        assert!(!world.disabled(key), "{key} is back");
    }
}

#[test]
fn what_connect_did_shows_in_a_toast_unless_the_agent_or_the_user_says_it() {
    let said = |connected: AppResult<McpConnect>| {
        let mut world = showing(CommandLineState::Installed, Vec::new());
        world
            .rt
            .update(move |s, _| show_connected(s, McpClient::ClaudeCode, connected));
        world.frame();
        toast(&world)
    };
    assert_eq!(
        said(Ok(McpConnect::Connected)).as_deref(),
        Some("Claude Code can use SkillBinder. Start a new Claude Code session to load it.")
    );
    assert_eq!(said(Ok(McpConnect::Opened)), None, "Cursor asks the user");
    assert_eq!(said(Ok(McpConnect::CommandMissing)), None, "cancelled");
    let failed = Err(AppError::validation("claude took too long."));
    assert_eq!(said(failed).as_deref(), Some("claude took too long."));
}

#[test]
fn copy_configuration_copies_the_installed_commands_path() {
    let mut world = showing(CommandLineState::Installed, Vec::new());
    let clipboard = rune::clipboard::memory();
    world.rt.use_clipboard(&clipboard);
    world.rt.click("settings-mcp-copy");
    world.frame();
    let expected = mcp_configuration(Path::new("/usr/local/bin/skillbinder"));
    let copied = clipboard.text();
    assert_eq!(copied.as_deref().map(String::as_str), Some(&*expected));
    assert_eq!(toast(&world).as_deref(), Some("Configuration copied"));
}

#[test]
fn copy_configuration_installs_a_missing_command_first() {
    let mut world = showing(CommandLineState::NotInstalled, Vec::new());
    let clipboard = rune::clipboard::memory();
    world.rt.use_clipboard(&clipboard);
    // The test world's engine refuses the install, so nothing is copied.
    world.rt.click("settings-mcp-copy");
    world.until("the install returns", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|window| window.toast.is_some())
    });
    world.frame();
    assert_eq!(
        toast(&world).as_deref(),
        Some("SkillBinder can't install `skillbinder` here.")
    );
    assert!(clipboard.text().is_none());
}
