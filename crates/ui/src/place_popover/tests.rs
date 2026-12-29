use crate::activity::Activity;
use crate::presets::preset_ink;
use crate::snapshot_query::fixture::{Fixture, agents, dirs};
use crate::testing::World;
use rune::Key;
use skillbinder_design::kit::kit;
use skillbinder_proto::{AppSnapshot, PresetColor};

/// Claude Code and Cursor are yours; pdf is on for Claude Code and in the app workspace, sql
/// is off, and the old workspace's folder is missing.
fn placed() -> Fixture {
    Fixture::new()
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .agent("cursor", "Cursor", ".cursor/skills", ".cursor/skills", true)
        .skill("pdf", "Read PDFs.", None)
        .hold("pdf", "default", agents(&["claude-code"]))
        .skill("sql", "Write SQL.", None)
        .workspace("app", &[".claude/skills"])
        .ws_hold("app", "pdf", dirs(&[".claude/skills"]))
        .workspace("old", &[".cursor/skills"])
        .missing()
}

fn opened(snapshot: AppSnapshot, skill: &str) -> World {
    let mut world = World::showing(snapshot);
    world.rt.click(&format!("place-{skill}"));
    world.frame();
    world
}

#[test]
fn the_trigger_shows_where_a_skill_is_on_or_a_dashed_plus() {
    let world = World::showing(placed().build());
    assert_eq!(
        world.help_of("place-agents-pdf").as_deref(),
        Some("Your agents\nClaude Code")
    );
    assert_eq!(
        world.help_of("place-workspaces-pdf").as_deref(),
        Some("app\nClaude Code")
    );
    assert!(!world.shows("place-agents-sql"));
    assert_eq!(world.help_of("place-sql").as_deref(), Some("Turn on"));
    let named = |name: &str| {
        let elements = world.rt.elements();
        elements
            .iter()
            .any(|element| element.accessible_name.as_deref() == Some(name))
    };
    assert!(named("Change where pdf is on") && named("Turn on sql"));
    let everywhere = placed()
        .hold("pdf", "default", skillbinder_proto::Targets::AllAgents)
        .build();
    let world = World::showing(everywhere);
    assert_eq!(
        world.help_of("place-agents-pdf").as_deref(),
        Some("Your agents\nAll agents")
    );
    let both = placed()
        .hold("pdf", "default", agents(&["claude-code", "cursor"]))
        .build();
    let world = World::showing(both);
    assert_eq!(
        world.help_of("place-agents-pdf").as_deref(),
        Some("Your agents\nClaude Code, Cursor")
    );
}

#[test]
fn a_workspaces_own_icon_leads_its_chip_and_its_block() {
    let mut snapshot = placed().build();
    snapshot.workspaces[0].color = Some(PresetColor::Blue);
    let world = opened(snapshot, "pdf");
    let ink = preset_ink(Some(PresetColor::Blue), &kit(false));
    for place in ["place-workspaces-pdf", "place-ws-app"] {
        let elements = world.rt.elements();
        let drawn = elements
            .iter()
            .filter(|element| element.path.contains(place))
            .any(|element| element.text_color == Some(ink));
        assert!(drawn, "{place} draws the workspace's icon in its color");
    }
}

#[test]
fn with_no_workspace_the_popover_has_no_workspaces_section() {
    let alone = Fixture::new()
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .skill("pdf", "Read PDFs.", None)
        .hold("pdf", "default", agents(&["claude-code"]))
        .build();
    let world = opened(alone, "pdf");
    assert!(world.shows("place-popover") && world.shows("agents-label"));
    assert!(!world.shows("workspaces-label") && !world.shows("place-workspaces"));
}

#[test]
fn the_popover_lists_agents_as_labeled_pills_and_a_block_per_workspace() {
    let world = opened(placed().build(), "pdf");
    assert!(world.shows("place-popover"));
    assert_eq!(
        world.help_of("place-preset").as_deref(),
        Some("Saved to Default")
    );
    assert!(world.shows("place-agent-claude-code") && world.shows("place-agent-cursor"));
    assert!(world.has_state("place-agent-claude-code", "checked"));
    assert!(!world.has_state("place-agent-cursor", "checked"));
    assert!(world.shows("place-ws-app") && world.shows("place-ws-old"));
    assert_eq!(
        world.text_of("status-old").as_deref(),
        Some("Folder missing")
    );
}

#[test]
fn space_opens_it_tab_stays_inside_and_escape_returns_focus_to_its_trigger() {
    let mut world = World::showing(placed().build());
    world.rt.update(|_, tx| tx.focus("place-pdf", true));
    world.frame();
    world.press(Key::Text(" ".to_owned()));
    assert!(world.shows("place-popover"), "Space opens the popover");
    for _ in 0..8 {
        world.press(Key::Tab);
        assert!(world.focus_within("place-popover"), "Tab left the popover");
    }
    world.press(Key::Escape);
    assert!(!world.shows("place-popover"));
    assert!(
        world.focus_within("place-pdf"),
        "focus returned to the trigger"
    );
}

#[test]
fn a_pill_runs_its_change_through_the_strip_and_the_row_follows() {
    let mut world = opened(placed().build(), "sql");
    world.rt.click("place-agent-cursor");
    world.frame();
    let running = world.rt.state.gate.running().cloned();
    let turning_on = Activity::Placing {
        skill: "sql".to_owned(),
        place: "Cursor".to_owned(),
        on: true,
    };
    assert_eq!(running, Some(turning_on));
    let strip = world.rt.state.window.as_ref().map(|w| w.strip.is_some());
    assert_eq!(strip, Some(true), "the strip blocks the app");
    world.publish(placed().hold("sql", "default", agents(&["cursor"])).build());
    assert_eq!(
        world.help_of("place-agents-sql").as_deref(),
        Some("Your agents\nCursor")
    );
}

#[test]
fn a_missing_workspaces_pills_and_a_blocked_app_press_nothing() {
    let mut world = opened(placed().build(), "pdf");
    world.rt.click("place-ws-old-.cursor/skills");
    world.frame();
    assert!(world.rt.state.gate.running().is_none());
    world.rt.update(|s, _| s.gate.command_change(true));
    world.frame();
    world.rt.click("place-agent-cursor");
    world.frame();
    assert!(
        world.rt.state.gate.running().is_none(),
        "a command's change blocks the pills"
    );
    world.rt.update(|s, _| s.gate.command_change(false));
    world.frame();
    world.rt.click("place-ws-app-.claude/skills");
    world.frame();
    let turning_off = Activity::Placing {
        skill: "pdf".to_owned(),
        place: "Claude Code in app".to_owned(),
        on: false,
    };
    assert_eq!(world.rt.state.gate.running().cloned(), Some(turning_off));
}

#[test]
fn the_popover_keeps_its_row_listed_and_closes_when_its_skill_goes() {
    let mut world = opened(placed().build(), "pdf");
    world.rt.update(|s, _| {
        if let Some(window) = &mut s.window {
            window.pages.library.filter.active = crate::snapshot_query::ActiveFilter::Inactive;
        }
    });
    world.frame();
    assert!(
        world.shows("skill-row-pdf"),
        "the open popover keeps its row"
    );
    let gone = Fixture::new()
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .skill("sql", "Write SQL.", None)
        .build();
    world.publish(gone);
    assert!(!world.shows("place-popover"));
}
