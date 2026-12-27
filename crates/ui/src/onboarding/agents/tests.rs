use super::{choice, saved_unticked};
use crate::onboarding::tests::{at, heading, step};
use crate::pages::library::copies::found_rows;
use crate::snapshot_query::fixture::{Fixture, HOME};
use crate::testing::World;
use rune::Key;
use skillbinder_proto::AppSnapshot;
use skillbinder_proto::OnboardingStep::{Agents, CommandLine, Import};
use std::collections::BTreeSet;

/// Two universal agents, Claude Code, and Cursor, all found; Cursor yours when `cursor`.
fn found(saved: bool, cursor: bool) -> AppSnapshot {
    let shared = ".agents/skills";
    let fixture = Fixture::new()
        .agent("amp", "Amp", shared, shared, true)
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .agent("codex", "Codex", shared, shared, true)
        .agent("cursor", "Cursor", ".cursor/skills", ".cursor/skills", true);
    let mut snapshot = at(
        fixture,
        &[(Agents, saved), (CommandLine, false), (Import, false)],
    );
    for agent in &mut snapshot.agents {
        agent.chosen = saved && (cursor || agent.id != "cursor");
    }
    snapshot
}

fn dirs(dirs: &[&str]) -> BTreeSet<String> {
    dirs.iter().map(|dir| format!("{HOME}/{dir}")).collect()
}

fn ticked(world: &World) -> Vec<&'static str> {
    let tiles = [
        "onboarding-agents-universal",
        "onboarding-agent-claude-code",
        "onboarding-agent-cursor",
    ];
    tiles
        .into_iter()
        .filter(|tile| world.has_state(tile, "checked"))
        .collect()
}

#[test]
fn every_row_starts_ticked_until_the_choice_is_saved_then_shows_it() {
    let snapshot = found(true, false);
    let rows = found_rows(&snapshot.agents, HOME);
    assert!(saved_unticked(&rows, &snapshot, false).is_empty());
    assert_eq!(
        saved_unticked(&rows, &snapshot, true),
        dirs(&[".cursor/skills"])
    );
}

#[test]
fn continue_saves_every_row_shown_and_the_ticked_ones_universal_as_one() {
    let snapshot = found(false, false);
    let rows = found_rows(&snapshot.agents, HOME);
    assert_eq!(rows.len(), 3, "Universal is one row");
    let (shown, chosen) = choice(&rows, &dirs(&[".cursor/skills"]));
    assert_eq!(
        shown,
        dirs(&[".agents/skills", ".claude/skills", ".cursor/skills"])
    );
    assert_eq!(chosen, dirs(&[".agents/skills", ".claude/skills"]));
    let (_, none) = choice(&rows, &shown);
    assert!(none.is_empty(), "zero ticked is allowed");
}

#[test]
fn found_agents_show_as_tiles_all_ticked_with_universal_spanning_the_row() {
    let mut world = World::showing(found(false, false));
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Choose your agents"));
    assert_eq!(ticked(&world).len(), 3, "all start ticked");
    assert_eq!(
        world
            .text_of("onboarding-agents-universal-detail")
            .as_deref(),
        Some("Amp, Codex")
    );
    assert_eq!(
        world.text_of("onboarding-agent-cursor-detail").as_deref(),
        Some("~/.cursor/skills")
    );
    let rect = |key: &str| {
        let elements = world.rt.elements();
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.map_or_else(|| panic!("{key} shows"), |e| e.rect)
    };
    let grid = rect("onboarding-agents");
    let (universal, claude, cursor) = (
        rect("onboarding-agents-universal"),
        rect("onboarding-agent-claude-code"),
        rect("onboarding-agent-cursor"),
    );
    assert_eq!(universal[2], grid[2], "Universal spans the row");
    assert_eq!(claude[2], cursor[2]);
    assert!(claude[2] * 3.0 < grid[2], "three columns");
    assert!(claude[2] * 3.0 > grid[2] * 0.9, "of equal width");
    assert_eq!(claude[1], cursor[1], "side by side");
}

#[test]
fn a_tile_toggles_and_continue_saves_with_none_ticked() {
    let mut world = World::onboarding(found(false, false));
    world.frame();
    world.rt.click("onboarding-agent-cursor");
    world.frame();
    assert_eq!(
        ticked(&world),
        [
            "onboarding-agents-universal",
            "onboarding-agent-claude-code"
        ]
    );
    // Return toggles the focused tile, as Space does.
    world.press(Key::Enter);
    assert_eq!(ticked(&world).len(), 3);
    for tile in [
        "onboarding-agents-universal",
        "onboarding-agent-claude-code",
        "onboarding-agent-cursor",
    ] {
        world.rt.click(tile);
        world.frame();
    }
    assert!(ticked(&world).is_empty());
    assert!(!world.disabled("onboarding-next"));
    world.rt.click("onboarding-next");
    world.frame();
    assert!(world.disabled("onboarding-next"), "it saves");
    world.rt.click("onboarding-agent-cursor");
    world.frame();
    assert!(ticked(&world).is_empty(), "no tile changes meanwhile");
    world.until("the choice is saved", |rt| rt.state.gate.attempt.is_none());
    world.frame();
    assert!(!world.shows("global-error"));
}

#[test]
fn a_refused_choice_says_why_and_keeps_its_ticks() {
    // This world's engine finished onboarding, so it takes no choice.
    let mut world = World::showing(found(false, false));
    world.frame();
    world.rt.click("onboarding-agent-cursor");
    world.frame();
    world.rt.click("onboarding-next");
    world.until("the save returns", |rt| rt.state.gate.attempt.is_none());
    world.frame();
    assert!(world.shows("global-error"));
    assert_eq!(ticked(&world).len(), 2);
}

#[test]
fn gone_back_to_it_shows_the_saved_choice_and_continue_saves_it_again() {
    let mut world = World::onboarding(found(true, false));
    world.frame();
    world.rt.click("onboarding-back");
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Choose your agents"));
    assert_eq!(
        ticked(&world),
        [
            "onboarding-agents-universal",
            "onboarding-agent-claude-code"
        ]
    );
    assert!(!world.shows("onboarding-continue"), "one Continue, its own");
    world.rt.click("onboarding-agent-cursor");
    world.frame();
    world.rt.click("onboarding-next");
    world.until("the choice is saved", |rt| rt.state.gate.attempt.is_none());
    world.publish(found(true, true));
    assert_eq!(heading(&world).0, step(2, 3, "").0, "it leads on again");
    world.rt.click("onboarding-back");
    world.frame();
    assert_eq!(ticked(&world).len(), 3, "the choice saved last");
}
