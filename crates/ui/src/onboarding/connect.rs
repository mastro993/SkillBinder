//! The Use SkillBinder with your agents step (spec's agents step, ADR 0027): the lead, a muted
//! line while Set up would install the command, then two columns of tiles, one per agent Connect
//! can connect whose agent is chosen, all ticked. Set up installs the command when it is missing,
//! then connects each ticked agent in turn; with every one connected, the step moves on after a
//! moment, and with a failure it stays, offering Try again. Skip, beside the primary as in the
//! prototype, Continue, or a completed Set up settles the step.

mod setting_up;
#[cfg(test)]
mod tests;

use super::agents::line;
use super::offers::{Link, Offers, offers};
use super::view::{StepView, button, lead, note, primary as primary_variant};
use super::{Place, edit, still};
use crate::logos::agent_logo;
use crate::short_work;
use crate::state::State;
use rune::{El, col, text};
use rune_kit::{ButtonVariant, Kit, Spinner};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::notice::working_notice;
use skillbinder_design::select_tile::SelectTile;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{
    AgentOption, CommandLineState, McpClient, McpClientState, McpClientStatus,
};
use std::collections::{BTreeMap, BTreeSet};

const TITLE: &str = "Use SkillBinder with your agents";
const LEAD: &str = "Your agents can find, install, and turn on skills for you. You can change \
                    this later in Settings.";
const INSTALLS: &str = "This also installs the skillbinder command.";
/// The tiles' order: the spec's, not Settings'.
const ORDER: [McpClient; 4] = [
    McpClient::ClaudeCode,
    McpClient::Codex,
    McpClient::Cursor,
    McpClient::VsCode,
];
/// Tiles per row.
const COLUMNS: usize = 2;

/// The agents the step shows: those Connect can connect whose agent is chosen, each with whether
/// it is connected already, in [`ORDER`].
fn shown(clients: &[McpClientStatus], agents: &[AgentOption]) -> Vec<(McpClient, bool)> {
    ORDER
        .into_iter()
        .filter_map(|client| {
            let status = clients.iter().find(|status| status.client == client)?;
            let chosen = agents
                .iter()
                .any(|agent| agent.id == client.agent() && agent.chosen);
            let connected = match status.state {
                McpClientState::Connected => true,
                McpClientState::NotConnected => false,
                McpClientState::NotFound { .. } => return None,
            };
            chosen.then_some((client, connected))
        })
        .collect()
}

/// The step's primary action.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Primary {
    /// Connects these agents.
    SetUp(Vec<McpClient>),
    /// Connects these agents again, after a failure.
    TryAgain(Vec<McpClient>),
    /// Every agent shown is connected, none is shown, or Set up connected every one still ticked:
    /// settles the step.
    Continue,
}

/// Whether Set up failed for an agent `shown` and still ticked. One unticked since holds nothing.
fn failed(
    shown: &[(McpClient, bool)],
    unticked: &BTreeSet<McpClient>,
    links: &BTreeMap<McpClient, Link>,
) -> bool {
    shown.iter().any(|(client, _)| {
        !unticked.contains(client) && matches!(links.get(client), Some(Link::Failed(_)))
    })
}

/// [`failed`] in the window.
fn any_failed(s: &State) -> bool {
    offers(s).is_some_and(|offers| {
        let clients = offers.clients.known();
        let shown = clients.map(|clients| shown(clients, &s.snapshot.agents));
        shown.is_some_and(|shown| failed(&shown, &offers.unticked, &offers.links))
    })
}

/// What the primary does: connects the ticked agents not connected yet, or, with none left,
/// leads on.
fn primary(
    shown: &[(McpClient, bool)],
    unticked: &BTreeSet<McpClient>,
    links: &BTreeMap<McpClient, Link>,
) -> Primary {
    let connected = |client: &McpClient, read: bool| {
        read || matches!(links.get(client), Some(Link::Connected | Link::Opened))
    };
    if shown.iter().all(|(client, read)| connected(client, *read)) {
        return Primary::Continue;
    }
    let targets: Vec<McpClient> = shown
        .iter()
        .filter(|(client, read)| !connected(client, *read) && !unticked.contains(client))
        .map(|(client, _)| *client)
        .collect();
    let set_up = |(client, _): &(McpClient, bool)| connected(client, false);
    if targets.is_empty() && shown.iter().any(set_up) {
        Primary::Continue
    } else if failed(shown, unticked, links) {
        Primary::TryAgain(targets)
    } else {
        Primary::SetUp(targets)
    }
}

/// The step at `place`; gone back to once settled, it offers no Skip, and the frame's Continue is
/// the primary.
pub(super) fn view(s: &State, place: &Place, k: &Kit) -> StepView {
    let mut body = vec![lead(LEAD, k)];
    let mut actions = Vec::new();
    if let Some(offers) = offers(s) {
        let command = offers.command.known();
        if command.is_some_and(|status| status.state == CommandLineState::NotInstalled) {
            body.push(note(INSTALLS, "onboarding-connect-installs", k));
        }
        match offers.clients.known() {
            None => {
                let reading = "Checking your agents…";
                body.push(working_notice("onboarding-connect-reading", reading, k));
            }
            Some(clients) => {
                let shown = shown(clients, &s.snapshot.agents);
                body.push(grid(offers, &shown, k));
                actions = buttons(s, place, offers, &shown, k);
            }
        }
    }
    StepView {
        title: TITLE,
        wide: false,
        body,
        leading: None,
        actions,
    }
}

/// Skip, then Set up, Try again after a failure, or Continue once every agent is connected, which
/// a settled step leaves to the frame's.
fn buttons(
    s: &State,
    place: &Place,
    offers: &Offers,
    shown: &[(McpClient, bool)],
    k: &Kit,
) -> Vec<El> {
    let (settled, still) = (place.settled(), still(s));
    let ghost = ButtonVariant::Ghost;
    let skip =
        (!settled).then(|| button("Skip", "onboarding-skip-connect", ghost, still, settle, k));
    let variant = primary_variant(settled);
    let connects = |label: &str, targets: Vec<McpClient>| {
        let inactive = still || targets.is_empty();
        let run = move |s: &mut State| setting_up::run(s, targets.clone());
        button(label, "onboarding-set-up", variant, inactive, run, k)
    };
    let primary = match primary(shown, &offers.unticked, &offers.links) {
        Primary::SetUp(targets) => Some(connects("Set up", targets)),
        Primary::TryAgain(targets) => Some(connects("Try again", targets)),
        Primary::Continue => (!settled).then(|| {
            let key = "onboarding-connect-continue";
            button("Continue", key, variant, still, settle, k)
        }),
    };
    skip.into_iter().chain(primary).collect()
}

/// [`COLUMNS`] columns of tiles; the frame scrolls the step when they do not fit.
fn grid(offers: &Offers, shown: &[(McpClient, bool)], k: &Kit) -> El {
    let lines = shown.chunks(COLUMNS).map(|chunk| {
        let tiles = chunk
            .iter()
            .map(|&(client, connected)| tile(offers, client, connected, k));
        line(tiles, COLUMNS)
    });
    col()
        .key("onboarding-connect-agents")
        .w_full()
        .gap(space::MD)
        .children(lines)
}

/// `client`'s tile: ticked unless unticked, or "Connected" in place of the check once it is.
fn tile(offers: &Offers, client: McpClient, connected: bool, k: &Kit) -> El {
    let key = format!("onboarding-connect-{}", client.id());
    let link = match connected {
        true => Some(&Link::Connected),
        false => offers.links.get(&client),
    };
    let logo = [agent_logo(client.agent())];
    let picked = connected || !offers.unticked.contains(&client);
    let tile = SelectTile::checkbox(key.as_str(), client.name(), picked)
        .media(avatar_stack(&logo, 1, k.c.page, k.c.page, k));
    let line = |line: &str, ink| {
        text(line)
            .key(format!("{key}-detail"))
            .font(style::BODY_SM)
            .color(ink)
            .wrap()
    };
    let toggles = move |s: &mut State| toggle(s, client);
    match link {
        None => tile.on_select(toggles),
        Some(Link::Failed(error)) => tile
            .detail(line(error, k.c.danger.fg), error.as_str())
            .on_select(toggles),
        Some(Link::Connected) => tile.corner(
            text("Connected")
                .key(format!("{key}-connected"))
                .font(style::BODY_SM)
                .color(k.c.success.fg),
        ),
        Some(Link::Connecting) => {
            let connecting = "Connecting…";
            tile.detail(line(connecting, k.c.text_muted), connecting)
                .corner(Spinner::new().size(glyph::SM).build(k))
        }
        Some(Link::Opened) => {
            let finish = format!("Finish in {}.", client.name());
            tile.detail(line(&finish, k.c.text_muted), finish)
        }
    }
    .build(k)
}

fn toggle(s: &mut State, client: McpClient) {
    if still(s) {
        return;
    }
    edit(s, |frame| {
        let unticked = &mut frame.offers.unticked;
        if !unticked.remove(&client) {
            unticked.insert(client);
        }
    });
}

/// Skip, Continue, or a completed Set up: saves that the step was asked, and moves on.
pub(super) fn settle(s: &mut State) {
    let client = s.svc.client.clone();
    let settling = async move { client.settle_connect_agents().await };
    short_work::run(s, settling, |_, _| {});
}
