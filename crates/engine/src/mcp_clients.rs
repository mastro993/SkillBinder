//! Connecting agents to SkillBinder's MCP server through their own installers (ADR 0026). One
//! table says, per agent, which program Connect runs and with what, how to disconnect, and how to
//! tell it is connected. SkillBinder never writes an agent's settings: it runs the agent's own
//! program, opens Cursor's install link, and only reads settings files to show the state.

mod link;
mod settings;
#[cfg(test)]
mod tests;

pub(crate) use link::open as open_link;

use crate::{places::Places, programs::Installers};
use skillbinder_proto::{AppError, AppResult, McpClient, McpClientState, McpClientStatus};
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    time::Duration,
};

/// The server's name in every agent's settings.
const NAME: &str = "skillbinder";
/// How long a status check may take.
const CHECK: Duration = Duration::from_secs(15);
/// How long an installer may take; VS Code's starts Electron.
const INSTALL: Duration = Duration::from_secs(60);

/// What Connect does for an agent.
#[derive(Debug, Eq, PartialEq)]
enum Invocation {
    /// Runs the agent's program with these arguments.
    Run(Vec<OsString>),
    /// Opens this link, where the agent asks the user.
    Open(String),
}

/// How an agent shows it is connected.
enum Connected {
    /// Its program succeeds with these arguments only while connected.
    Succeeds(&'static [&'static str]),
    /// One of its settings files names the server under this key.
    Names {
        files: fn(&Places) -> Vec<PathBuf>,
        key: &'static str,
    },
}

/// One agent's row of ADR 0026's table.
struct Entry {
    client: McpClient,
    /// The program Connect runs; `None` when it opens a link instead.
    tool: Option<&'static str>,
    /// The folder that shows the agent is on this computer, though its program may not be found.
    folder: fn(&Places) -> PathBuf,
    connect: fn(&Path) -> Invocation,
    /// The arguments that remove the connection, empty when only the agent can.
    disconnect: &'static [&'static str],
    connected: Connected,
}

const TABLE: [Entry; 4] = [
    Entry {
        client: McpClient::ClaudeCode,
        tool: Some("claude"),
        folder: claude_folder,
        connect: claude_connect,
        disconnect: &["mcp", "remove", "--scope", "user", NAME],
        connected: Connected::Succeeds(&["mcp", "get", NAME]),
    },
    Entry {
        client: McpClient::Codex,
        tool: Some("codex"),
        folder: codex_folder,
        connect: codex_connect,
        disconnect: &["mcp", "remove", NAME],
        connected: Connected::Succeeds(&["mcp", "get", NAME]),
    },
    Entry {
        client: McpClient::VsCode,
        tool: Some("code"),
        folder: settings::vs_code_user,
        connect: vs_code_connect,
        disconnect: &[],
        connected: Connected::Names {
            files: settings::vs_code_files,
            key: "servers",
        },
    },
    Entry {
        client: McpClient::Cursor,
        tool: None,
        folder: cursor_folder,
        connect: cursor_connect,
        disconnect: &[],
        connected: Connected::Names {
            files: cursor_files,
            key: "mcpServers",
        },
    },
];

fn entry(client: McpClient) -> &'static Entry {
    match client {
        McpClient::ClaudeCode => &TABLE[0],
        McpClient::Codex => &TABLE[1],
        McpClient::VsCode => &TABLE[2],
        McpClient::Cursor => &TABLE[3],
    }
}

fn arguments<'a>(
    before: impl IntoIterator<Item = &'a str>,
    command: &Path,
    after: &[&str],
) -> Vec<OsString> {
    before
        .into_iter()
        .map(OsString::from)
        .chain([command.as_os_str().to_owned()])
        .chain(after.iter().map(OsString::from))
        .collect()
}

fn claude_connect(command: &Path) -> Invocation {
    let before = ["mcp", "add", "--scope", "user", NAME, "--"];
    Invocation::Run(arguments(before, command, &["mcp"]))
}

fn codex_connect(command: &Path) -> Invocation {
    Invocation::Run(arguments(["mcp", "add", NAME, "--"], command, &["mcp"]))
}

fn vs_code_connect(command: &Path) -> Invocation {
    let server = serde_json::json!({
        "name": NAME, "command": command.to_string_lossy(), "args": ["mcp"]
    });
    Invocation::Run(vec!["--add-mcp".into(), server.to_string().into()])
}

fn cursor_connect(command: &Path) -> Invocation {
    Invocation::Open(link::cursor(NAME, command))
}

fn claude_folder(places: &Places) -> PathBuf {
    places.home.join(".claude")
}

fn codex_folder(places: &Places) -> PathBuf {
    places
        .variable("CODEX_HOME")
        .unwrap_or_else(|| places.home.join(".codex"))
}

fn cursor_folder(places: &Places) -> PathBuf {
    places.home.join(".cursor")
}

fn cursor_files(places: &Places) -> Vec<PathBuf> {
    vec![cursor_folder(places).join("mcp.json")]
}

/// The agents' programs and settings, as this app finds them.
#[derive(Clone)]
pub(crate) struct McpClients {
    installers: Installers,
}

impl McpClients {
    pub(crate) fn new(installers: Installers) -> Self {
        Self { installers }
    }

    /// Every agent on this computer, in the table's order, with its state.
    pub(crate) fn statuses(&self) -> Vec<McpClientStatus> {
        TABLE
            .iter()
            .filter_map(|entry| {
                let state = self.state(entry)?;
                Some(McpClientStatus {
                    client: entry.client,
                    state,
                })
            })
            .collect()
    }

    /// The agents on this computer Connect can connect: their program is found, or Cursor's
    /// folder is there. It never runs their programs, so onboarding can check it each time.
    pub(crate) fn connectable(&self) -> Vec<McpClient> {
        TABLE
            .iter()
            .filter(|entry| match entry.tool {
                Some(tool) => self.find(tool).is_some(),
                None => (entry.folder)(&self.installers.places).is_dir(),
            })
            .map(|entry| entry.client)
            .collect()
    }

    /// `entry`'s state, or `None` when the agent is not on this computer.
    fn state(&self, entry: &Entry) -> Option<McpClientState> {
        let program = entry.tool.and_then(|tool| self.find(tool));
        if program.is_none() && !(entry.folder)(&self.installers.places).is_dir() {
            return None;
        }
        let connected = match &entry.connected {
            Connected::Names { files, key } => {
                settings::names_server(&files(&self.installers.places), key, NAME)
            }
            Connected::Succeeds(args) => program
                .as_ref()
                .is_some_and(|program| self.installers.run(program, args, CHECK).is_ok()),
        };
        Some(match (connected, entry.tool, program) {
            (true, ..) => McpClientState::Connected,
            (false, Some(tool), None) => McpClientState::NotFound { tool },
            (false, ..) => McpClientState::NotConnected,
        })
    }

    /// Connects `client` to the server at `command`: runs its installer, or returns the link that
    /// asks the user.
    pub(crate) fn connect(&self, client: McpClient, command: &Path) -> AppResult<Option<String>> {
        let entry = entry(client);
        match (entry.connect)(command) {
            Invocation::Open(link) => Ok(Some(link)),
            Invocation::Run(args) => {
                self.run_tool(entry, &args)?;
                Ok(None)
            }
        }
    }

    /// Removes `client`'s connection, where SkillBinder can.
    pub(crate) fn disconnect(&self, client: McpClient) -> AppResult<()> {
        let entry = entry(client);
        if entry.disconnect.is_empty() {
            return Err(AppError::validation(format!(
                "Remove SkillBinder in {}.",
                client.name()
            )));
        }
        self.run_tool(entry, entry.disconnect)
    }

    fn run_tool(&self, entry: &Entry, args: &[impl AsRef<OsStr>]) -> AppResult<()> {
        self.installers
            .run_tool(entry.tool.unwrap_or(NAME), args, INSTALL)
            .map(drop)
    }

    fn find(&self, tool: &str) -> Option<PathBuf> {
        self.installers.find(tool)
    }
}
