//! The engine's side of Settings › Agents › MCP server (ADR 0026): which agents are connected,
//! and Connect and Disconnect, each on a thread of its own, since the agents' programs take a
//! moment and installing the command first may wait on the administrator prompt (ADR 0027).

use super::{Engine, action::Action, command_line::on_own_thread};
use crate::mcp_clients::open_link;
use skillbinder_proto::*;

impl Engine {
    /// Every agent Connect knows that is on this computer, and whether it is connected.
    pub async fn mcp_clients(&self) -> AppResult<Vec<McpClientStatus>> {
        let clients = self.owner.mcp_clients.clone();
        self.action(Action::McpClients, Vec::new(), |_| {
            on_own_thread("skillbinder-mcp-clients", move || Ok(clients.statuses()))
        })
        .await
    }
    /// Connects `client` to the installed command, installing the command first when it is
    /// missing, or opens the link where the agent asks the user.
    pub async fn connect_mcp(&self, client: McpClient) -> AppResult<McpConnect> {
        let (command_line, clients) = (
            self.owner.command_line.clone(),
            self.owner.mcp_clients.clone(),
        );
        let subject = vec![("agent", client.id().to_owned())];
        let connected = on_own_thread("skillbinder-mcp-clients", move || {
            let mut command = command_line.status();
            if command.state == CommandLineState::NotInstalled {
                command = command_line.install()?;
            }
            match command.state {
                CommandLineState::NotInstalled => return Ok(McpConnect::CommandMissing),
                CommandLineState::InTheWay | CommandLineState::CannotInstall(_) => {
                    return Err(AppError::validation(
                        "SkillBinder can't install `skillbinder` here.",
                    ));
                }
                CommandLineState::Installed
                | CommandLineState::NotOnPath
                | CommandLineState::Homebrew
                | CommandLineState::OtherApp => {}
            }
            Ok(match clients.connect(client, &command.path)? {
                Some(link) => {
                    open_link(&link)?;
                    McpConnect::Opened
                }
                None => McpConnect::Connected,
            })
        });
        self.action(Action::ConnectMcp, subject, |_| connected)
            .await
    }
    /// Removes `client`'s connection, for the agents whose program can.
    pub async fn disconnect_mcp(&self, client: McpClient) -> AppResult<()> {
        let clients = self.owner.mcp_clients.clone();
        let subject = vec![("agent", client.id().to_owned())];
        self.action(Action::DisconnectMcp, subject, |_| {
            on_own_thread("skillbinder-mcp-clients", move || {
                clients.disconnect(client)
            })
        })
        .await
    }
}
