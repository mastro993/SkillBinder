use super::{found_line, pending, question};
use crate::activity::Activity;
use crate::shell::page_key;
use crate::snapshot_query::fixture::{Fixture, HOME};
use crate::state::Route;
use crate::testing::World;
use rune::machine::Seq;
use skillbinder_proto::AppSnapshot;
use std::collections::BTreeSet;

const KIRO: (&str, &str) = ("kiro-cli", "Kiro CLI");
const WINDSURF: (&str, &str) = ("windsurf", "Windsurf");

/// Claude Code is yours; Cursor was asked about and left off; Hermes Agent is not found; the
/// `fresh` agents, by id and name, are found and were never asked about.
fn found(fresh: &[(&str, &str)]) -> AppSnapshot {
    let known = [
        ("claude-code", "Claude Code"),
        ("cursor", "Cursor"),
        ("hermes-agent", "Hermes Agent"),
    ];
    let agents = known.iter().chain(fresh);
    let fixture = agents.fold(Fixture::new(), |fixture, (id, name)| {
        let dir = format!(".{id}/skills");
        fixture.agent(id, name, &dir, &dir, *id == "claude-code")
    });
    let mut snapshot = fixture.build();
    for agent in &mut snapshot.agents {
        agent.detected = agent.id != "hermes-agent";
        agent.asked = matches!(agent.id.as_str(), "claude-code" | "cursor");
    }
    snapshot
}

fn dirs(ids: &[&str]) -> BTreeSet<String> {
    let dir = |id: &&str| format!("{HOME}/.{id}/skills");
    ids.iter().map(dir).collect()
}

fn title(world: &World) -> Option<String> {
    let shown = world.shows("agent-notice-title");
    shown.then(|| world.text_of("agent-notice-title"))?
}

fn answered(world: &World) -> Option<&BTreeSet<String>> {
    let window = world.rt.state.window.as_ref();
    window.map(|window| &window.notices.answered)
}

#[test]
fn only_found_agents_never_asked_about_wait_for_the_notice() {
    let agents = found(&[KIRO, WINDSURF]).agents;
    let names = |answered: &BTreeSet<String>| -> Vec<String> {
        let rows = pending(&agents, HOME, answered);
        rows.into_iter().map(|row| row.name).collect()
    };
    assert_eq!(names(&BTreeSet::new()), ["Kiro CLI", "Windsurf"]);
    let kiro = names(&dirs(&["windsurf"]));
    assert_eq!(kiro, ["Kiro CLI"], "an answer counts at once");
}

#[test]
fn the_found_line_names_two_agents_then_counts_the_rest() {
    let four = ["Codex", "Windsurf", "Kiro CLI", "Hermes Agent"];
    assert_eq!(found_line(&four[..1]), "Found Codex.");
    assert_eq!(found_line(&four[..2]), "Found Codex and Windsurf.");
    assert_eq!(found_line(&four), "Found Codex, Windsurf, and 2 more.");
    assert_eq!(question(false), "Let SkillBinder manage its skills?");
    assert_eq!(question(true), "Let SkillBinder manage their skills?");
}

#[test]
fn one_new_agent_is_managed_under_the_strip_or_left_off() {
    let mut world = World::showing(found(&[KIRO]));
    assert_eq!(title(&world).as_deref(), Some("Found Kiro CLI."));
    world.rt.click("agent-notice-manage");
    world.frame();
    let turning_on = Activity::TurningOn {
        agents: vec!["Kiro CLI".to_owned()],
    };
    assert_eq!(world.rt.state.gate.running(), Some(&turning_on));
    world.pass(1.0);
    assert_eq!(title(&world), None);

    let mut world = World::showing(found(&[KIRO]));
    world.rt.click("agent-notice-not-now");
    world.pass(1.0);
    assert_eq!(title(&world), None);
    assert!(world.rt.state.gate.change.is_none(), "nothing turns on");
    assert_eq!(answered(&world), Some(&dirs(&["kiro-cli"])));
}

#[test]
fn several_are_reviewed_in_settings_or_closed_as_not_now() {
    let mut world = World::showing(found(&[KIRO, WINDSURF]));
    let several = title(&world);
    assert_eq!(several.as_deref(), Some("Found Kiro CLI and Windsurf."));
    assert!(world.shows("agent-notice-manage-all"));
    world.rt.click("agent-notice-review");
    world.pass(1.0);
    let window = world.rt.state.window.as_ref();
    let route = window.map(|window| window.nav.route());
    assert_eq!(route, Some(&Route::Settings));
    assert!(world.has_state("settings-agents-tab", "selected"));
    assert!(world.shows("settings-agent-windsurf-switch"));
    assert!(!world.has_state("settings-agent-windsurf-switch", "checked"));
    assert_eq!(title(&world), None);

    let mut world = World::showing(found(&[KIRO, WINDSURF]));
    world.rt.click("close");
    world.pass(1.0);
    assert_eq!(title(&world), None);
    assert_eq!(answered(&world), Some(&dirs(&["kiro-cli", "windsurf"])));
}

#[test]
fn review_from_a_scrolled_settings_opens_the_agents_at_their_top() {
    let more: Vec<_> = (0..30).map(|n| format!("agent-{n}")).collect();
    let fresh: Vec<_> = more.iter().map(|id| (id.as_str(), id.as_str())).collect();
    let mut world = World::showing(found(&fresh));
    world.rt.click("nav-settings");
    world.frame();
    let page = page_key(&Route::Settings);
    let offset = |world: &World| world.rt.scroll_offset_f64(&page).map(|(_, y)| y);
    let scrolled = page.clone();
    world.rt.update(move |_, tx| tx.scroll_page(scrolled, 2));
    world.pass(1.0);
    assert!(offset(&world) > Some(0.0), "it scrolled");
    world.rt.click("agent-notice-review");
    world.pass(1.0);
    assert!(world.has_state("settings-agents-tab", "selected"));
    assert_eq!(offset(&world), Some(0.0));
}

#[test]
fn it_keeps_waiting_while_a_change_blocks_and_takes_in_an_agent_found_later() {
    let mut world = World::showing(found(&[KIRO]));
    let attempt = Seq::new().next();
    world.rt.update(move |s, _| s.gate.attempt = Some(attempt));
    world.frame();
    world.rt.click("agent-notice-not-now");
    world.pass(1.0);
    assert!(title(&world).is_some(), "a reply does nothing meanwhile");
    world.publish(found(&[KIRO, WINDSURF]));
    let both = title(&world);
    assert_eq!(both.as_deref(), Some("Found Kiro CLI and Windsurf."));

    let mut first = found(&[KIRO]);
    first.bootstrap.onboarding.finished = false;
    assert_eq!(title(&World::showing(first)), None, "not in onboarding");
}
