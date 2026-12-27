//! What the command and agents steps know (ADR 0027): the command's state and the agents'
//! connections, read from the engine when either step shows, and what Install and Set up did.

use super::edit;
use crate::state::State;
use skillbinder_proto::{CommandLineStatus, McpClient, McpClientStatus};
use std::collections::{BTreeMap, BTreeSet};

/// What Install did in the command step.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) enum Install {
    #[default]
    Idle,
    Running,
    Failed(String),
}

/// What Set up did for one agent's tile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Link {
    Connecting,
    Connected,
    /// Cursor's install link opened; Cursor asks the user.
    Opened,
    Failed(String),
}

/// An answer of the engine's, asked for once.
#[derive(Debug, Default)]
pub(super) enum Read<T> {
    #[default]
    Unasked,
    Asked,
    Known(T),
}

impl<T> Read<T> {
    pub(super) fn known(&self) -> Option<&T> {
        match self {
            Self::Known(answer) => Some(answer),
            Self::Unasked | Self::Asked => None,
        }
    }

    /// Whether to ask now, which it then counts as asked.
    fn ask(&mut self) -> bool {
        let unasked = matches!(self, Self::Unasked);
        if unasked {
            *self = Self::Asked;
        }
        unasked
    }
}

#[derive(Default)]
pub(super) struct Offers {
    pub(super) command: Read<CommandLineStatus>,
    pub(super) install: Install,
    /// The agents Connect knows that are on this computer, read once the agents step shows.
    pub(super) clients: Read<Vec<McpClientStatus>>,
    /// The tiles of the agents step left unticked; every tile starts ticked.
    pub(super) unticked: BTreeSet<McpClient>,
    pub(super) links: BTreeMap<McpClient, Link>,
}

/// What the steps know in the window.
pub(super) fn offers(s: &State) -> Option<&Offers> {
    s.window.as_ref().map(|window| &window.onboarding.offers)
}

/// Reads the command's state once, as either step shows.
pub(super) fn read_command(s: &mut State) {
    let Some(window) = &mut s.window else {
        return;
    };
    if !window.onboarding.offers.command.ask() {
        return;
    }
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let status = client.command_line_status().await;
        app.update(move |s, _| {
            if let Ok(status) = status {
                edit(s, |frame| frame.offers.command = Read::Known(status));
            }
        });
    });
}

/// Reads the command's state again, after an action that may have installed it.
pub(super) fn reread_command(s: &mut State) {
    edit(s, |frame| frame.offers.command = Read::Unasked);
}

/// Reads the agents' connections once, as the agents step shows. Unread, the step offers no agent
/// and leads on with Continue.
pub(super) fn read_clients(s: &mut State) {
    let Some(window) = &mut s.window else {
        return;
    };
    if !window.onboarding.offers.clients.ask() {
        return;
    }
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let clients = client.mcp_clients().await.unwrap_or_default();
        app.update(move |s, tx| {
            edit(s, |frame| frame.offers.clients = Read::Known(clients));
            tx.animated();
        });
    });
}
