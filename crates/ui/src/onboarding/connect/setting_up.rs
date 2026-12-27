//! Set up: connecting the ticked agents one after another while the gate refuses other work. The
//! first installs the command when it is missing.

use super::super::offers::{Link, reread_command};
use super::super::{Held, edit, shown};
use crate::short_work;
use crate::state::State;
use skillbinder_proto::{AppResult, McpClient, McpConnect};

/// How Set up ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ended {
    /// It tried every agent.
    Tried,
    /// The user cancelled the administrator prompt, which leaves the step as it was.
    Cancelled,
}

/// Connects `targets` in turn, each tile showing how its agent's went.
pub(super) fn run(s: &mut State, targets: Vec<McpClient>) {
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    let connecting = async move {
        for target in targets {
            app.update(move |s, tx| {
                set_link(s, target, Some(Link::Connecting));
                tx.animated();
            });
            let connected = client.connect_mcp(target).await;
            let link = link(connected);
            let ended = link.is_none();
            app.update(move |s, tx| {
                set_link(s, target, link);
                tx.animated();
            });
            if ended {
                return Ok(Ended::Cancelled);
            }
        }
        Ok(Ended::Tried)
    };
    short_work::run(s, connecting, |s, ended| {
        if matches!(ended, Ok(Ended::Tried)) {
            tried(s);
        }
    });
}

/// What connecting an agent did, or nothing once the user cancelled installing the command.
fn link(connected: AppResult<McpConnect>) -> Option<Link> {
    match connected {
        Ok(McpConnect::Connected) => Some(Link::Connected),
        Ok(McpConnect::Opened) => Some(Link::Opened),
        Ok(McpConnect::CommandMissing) => None,
        Err(error) => Some(Link::Failed(error.message)),
    }
}

fn set_link(s: &mut State, client: McpClient, link: Option<Link>) {
    edit(s, |frame| {
        let links = &mut frame.offers.links;
        match link {
            Some(link) => links.insert(client, link),
            None => links.remove(&client),
        };
    });
}

/// With every agent connected, the step moves on after a moment; with a failure it stays.
pub(super) fn tried(s: &mut State) {
    reread_command(s);
    let place = shown(s);
    edit(s, |frame| {
        let mut links = frame.offers.links.values();
        if !links.any(|link| matches!(link, Link::Failed(_))) {
            frame.held = place.map(Held::moment);
        }
    });
}
