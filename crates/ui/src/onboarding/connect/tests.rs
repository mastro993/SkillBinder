use super::{Primary, primary, shown};
use crate::onboarding::edit;
use crate::onboarding::offers::{Link, Read};
use crate::onboarding::tests::{at, heading, step};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::McpClient::{self, ClaudeCode, Codex, Cursor, VsCode};
use skillbinder_proto::McpClientState::{Connected, NotConnected, NotFound};
use skillbinder_proto::OnboardingStep::{Agents, ConnectAgents, Import};
use skillbinder_proto::{
    AppSnapshot, CommandLineState, CommandLineStatus, McpClientState, McpClientStatus,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const TITLE: &str = "Use SkillBinder with your agents";

fn read(clients: &[(McpClient, McpClientState)]) -> Vec<McpClientStatus> {
    let read = |&(client, state)| McpClientStatus { client, state };
    clients.iter().map(read).collect()
}

/// Claude Code and Cursor chosen, Codex found, at the step.
fn steps(settled: bool) -> AppSnapshot {
    let agent = |fixture: Fixture, id: &str, name: &str, yours: bool| {
        let dir = format!(".{id}/skills");
        fixture.agent(id, name, &dir, &dir, yours)
    };
    let fixture = agent(Fixture::new(), "claude-code", "Claude Code", true);
    let fixture = agent(fixture, "codex", "Codex", false);
    let fixture = agent(fixture, "cursor", "Cursor", true);
    at(
        fixture,
        &[(Agents, true), (ConnectAgents, settled), (Import, false)],
    )
}

/// The step showing `clients` as read, with the command not installed.
fn offering(settled: bool, clients: &[(McpClient, McpClientState)]) -> World {
    let mut world = World::showing(steps(settled));
    world.frame();
    if settled {
        world.rt.click("onboarding-back");
        world.frame();
    } else {
        assert_eq!(
            world.text_of("onboarding-connect-reading").as_deref(),
            Some("Checking your agents…")
        );
    }
    world.until("the engine answers", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|w| {
            let offers = &w.onboarding.offers;
            offers.clients.known().is_some() && offers.command.known().is_some()
        })
    });
    let clients = read(clients);
    world.rt.update(move |s, _| {
        let missing = CommandLineStatus {
            state: CommandLineState::NotInstalled,
            path: PathBuf::from("/usr/local/bin/skillbinder"),
        };
        edit(s, |frame| {
            frame.offers.clients = Read::Known(clients);
            frame.offers.command = Read::Known(missing);
        });
    });
    world.frame();
    world
}

#[test]
fn tiles_show_the_connectable_agents_whose_agent_is_chosen_in_the_specs_order() {
    let clients = read(&[
        (ClaudeCode, Connected),
        (VsCode, NotConnected),
        (Cursor, NotConnected),
        (Codex, NotFound { tool: "codex" }),
    ]);
    let every = ["claude-code", "codex", "cursor", "github-copilot"];
    let agents = every
        .into_iter()
        .fold(Fixture::new(), |fixture, id| {
            fixture.agent(id, id, ".x/skills", ".x/skills", true)
        })
        .build()
        .agents;
    assert_eq!(
        shown(&clients, &agents),
        [(ClaudeCode, true), (Cursor, false), (VsCode, false)]
    );
    let unchosen = steps(false).agents;
    assert_eq!(
        shown(
            &read(&[(ClaudeCode, Connected), (Codex, Connected)]),
            &unchosen
        ),
        [(ClaudeCode, true)]
    );
}

#[test]
fn the_primary_sets_up_the_ticked_agents_retries_failures_and_leads_on_once_all_connect() {
    let shown = [(ClaudeCode, true), (Codex, false), (Cursor, false)];
    let none = BTreeSet::new();
    let mut links = BTreeMap::new();
    assert_eq!(
        primary(&shown, &none, &links),
        Primary::SetUp(vec![Codex, Cursor])
    );
    let unticked: BTreeSet<_> = [Codex, Cursor].into();
    assert_eq!(
        primary(&shown, &unticked, &links),
        Primary::SetUp(Vec::new())
    );

    links.insert(Codex, Link::Failed("codex failed.".to_owned()));
    links.insert(Cursor, Link::Opened);
    assert_eq!(
        primary(&shown, &none, &links),
        Primary::TryAgain(vec![Codex])
    );
    // Unticked, the one that failed holds nothing: Set up connected every other.
    assert_eq!(primary(&shown, &[Codex].into(), &links), Primary::Continue);
    links.remove(&Cursor);
    assert_eq!(
        primary(&shown, &[Codex].into(), &links),
        Primary::SetUp(vec![Cursor])
    );
    links.extend([(Codex, Link::Connected), (Cursor, Link::Opened)]);
    assert_eq!(primary(&shown, &none, &links), Primary::Continue);
    assert_eq!(primary(&[], &none, &BTreeMap::new()), Primary::Continue);
}

#[test]
fn it_offers_each_agent_ticked_and_says_set_up_installs_the_command() {
    let mut world = offering(false, &[(ClaudeCode, NotConnected), (Cursor, NotConnected)]);
    assert_eq!(heading(&world), step(2, 3, TITLE));
    assert_eq!(
        world.text_of("onboarding-connect-installs").as_deref(),
        Some("This also installs the skillbinder command.")
    );
    for tile in [
        "onboarding-connect-claude-code",
        "onboarding-connect-cursor",
    ] {
        assert!(world.has_state(tile, "checked"), "{tile}");
        world.rt.click(tile);
        world.frame();
        assert!(!world.has_state(tile, "checked"), "{tile}");
    }
    assert!(world.disabled("onboarding-set-up"), "nothing is ticked");
    assert!(!world.disabled("onboarding-skip-connect"));
}

#[test]
fn set_up_shows_each_agents_failure_on_its_tile_and_offers_try_again() {
    // The engine of a test world can't install the command, so it connects nothing.
    let mut world = offering(false, &[(ClaudeCode, NotConnected), (Cursor, NotConnected)]);
    world.rt.click("onboarding-connect-cursor");
    world.frame();
    world.rt.click("onboarding-set-up");
    world.frame();
    assert!(world.disabled("onboarding-skip-connect"), "it runs");
    world.until("Set up ends", |rt| rt.state.gate.attempt.is_none());
    world.frame();
    assert_eq!(
        world
            .text_of("onboarding-connect-claude-code-detail")
            .as_deref(),
        Some("SkillBinder can't install `skillbinder` here.")
    );
    assert!(!world.shows("onboarding-connect-cursor-detail"), "unticked");
    assert_eq!(
        world.name_of("onboarding-set-up").as_deref(),
        Some("Try again")
    );
    world.pass(1.5);
    assert_eq!(heading(&world), step(2, 3, TITLE), "a failure stays");
}

#[test]
fn with_every_agent_connected_continue_settles_the_step() {
    let mut world = offering(false, &[(ClaudeCode, Connected), (Cursor, Connected)]);
    assert_eq!(
        world
            .text_of("onboarding-connect-cursor-connected")
            .as_deref(),
        Some("Connected")
    );
    world.rt.click("onboarding-connect-cursor");
    world.frame();
    assert!(!world.shows("onboarding-set-up"), "it toggles nothing");
    world.rt.click("onboarding-connect-continue");
    world.until("the step settles", |rt| rt.state.gate.attempt.is_none());
    world.publish(steps(true));
    assert_eq!(heading(&world), step(3, 3, "Import your skills"));
}

#[test]
fn a_set_up_that_connects_every_agent_moves_on_after_a_moment() {
    let mut world = offering(false, &[(ClaudeCode, NotConnected), (Cursor, NotConnected)]);
    world.rt.update(|s, _| {
        edit(s, |frame| {
            frame.offers.links = [(ClaudeCode, Link::Connected), (Cursor, Link::Opened)].into();
        });
        super::setting_up::tried(s);
    });
    world.frame();
    assert_eq!(
        world.text_of("onboarding-connect-cursor-detail").as_deref(),
        Some("Finish in Cursor.")
    );
    assert!(world.disabled("onboarding-connect-continue"));
    assert!(world.rt.state.gate.attempt.is_none());
    world.pass(1.1);
    assert!(world.rt.state.gate.attempt.is_some(), "it settles the step");
    world.until("the step settles", |rt| rt.state.gate.attempt.is_none());
    world.publish(steps(true));
    assert_eq!(heading(&world), step(3, 3, "Import your skills"));
}

#[test]
fn an_agent_unticked_after_it_failed_no_longer_holds_the_step() {
    let mut world = offering(false, &[(ClaudeCode, NotConnected), (Cursor, NotConnected)]);
    world.rt.update(|s, _| {
        edit(s, |frame| {
            let failed = Link::Failed("claude failed.".to_owned());
            frame.offers.links = [(ClaudeCode, failed), (Cursor, Link::Connected)].into();
        });
        super::setting_up::tried(s);
    });
    world.frame();
    assert_eq!(
        world.name_of("onboarding-set-up").as_deref(),
        Some("Try again")
    );
    world.rt.click("onboarding-connect-claude-code");
    world.frame();
    assert!(!world.disabled("onboarding-connect-continue"));
    assert!(!world.shows("onboarding-set-up"));

    // The rest connected with Try again: the step moves on by itself.
    world.rt.update(|s, _| super::setting_up::tried(s));
    world.pass(1.2);
    world.until("the step settles", |rt| rt.state.gate.attempt.is_none());
    world.publish(steps(true));
    assert_eq!(heading(&world), step(3, 3, "Import your skills"));
}

#[test]
fn gone_back_to_it_offers_no_skip_and_the_frames_continue_leads_on() {
    let world = offering(true, &[(ClaudeCode, Connected), (Cursor, NotConnected)]);
    assert_eq!(heading(&world), step(2, 3, TITLE));
    assert!(!world.shows("onboarding-skip-connect"));
    assert!(world.shows("onboarding-set-up") && world.shows("onboarding-continue"));
}
