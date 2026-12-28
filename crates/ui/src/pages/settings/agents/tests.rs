use super::super::tests::settings;
use super::{Detail, NONE_FOUND, TURNED_OFF, detail};
use crate::activity::Activity;
use crate::pages::library::copies::found_rows;
use crate::snapshot_query::fixture::{Fixture, HOME};
use crate::state::Change;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::AppSnapshot;
use std::collections::BTreeSet;

/// Amp and Codex, which read Universal's directory, on; Cursor and Gemini CLI found and off;
/// Windsurf not found.
fn found() -> AppSnapshot {
    let agents = [
        ("amp", "Amp", ".agents/skills", true),
        ("codex", "Codex", ".agents/skills", true),
        ("cursor", "Cursor", ".cursor/skills", false),
        ("gemini-cli", "Gemini CLI", ".gemini/skills", false),
        ("windsurf", "Windsurf", ".windsurf/skills", false),
    ];
    let fixture = agents
        .into_iter()
        .fold(Fixture::new(), |fixture, (id, name, dir, yours)| {
            fixture.agent(id, name, ".agents/skills", dir, yours)
        });
    let mut snapshot = fixture.build();
    for agent in &mut snapshot.agents {
        agent.detected = agent.id != "windsurf";
        agent.asked = true;
    }
    snapshot
}

fn agents(snapshot: AppSnapshot) -> World {
    let mut world = settings(snapshot);
    world.rt.click("settings-agents-tab");
    world.frame();
    world
}

#[test]
fn an_agent_turned_off_since_launch_says_its_skills_stay_until_it_is_on_again() {
    let snapshot = found();
    let rows = found_rows(&snapshot.agents, HOME);
    let off = BTreeSet::from([format!("{HOME}/.cursor/skills")]);
    let read = |index: usize, on| detail(&rows[index], on, &off, HOME);
    let folder = |folder: &str| Detail::Folder(folder.to_owned());
    assert_eq!(read(0, true), Detail::Words("Amp, Codex".to_owned()));
    assert_eq!(read(1, false), Detail::Words(TURNED_OFF.to_owned()));
    assert_eq!(read(1, true), folder("~/.cursor/skills"));
    let never_on = read(2, false);
    assert_eq!(never_on, folder("~/.gemini/skills"), "it keeps its folder");
}

#[test]
fn every_found_agent_has_a_switch_universal_first() {
    let world = agents(found());
    let keys = world.keys("settings-agent");
    let rows = keys.iter().filter_map(|key| key.strip_suffix("-switch"));
    assert_eq!(
        rows.collect::<Vec<_>>(),
        [
            "settings-agents-universal",
            "settings-agent-cursor",
            "settings-agent-gemini-cli"
        ]
    );
    assert!(world.has_state("settings-agents-universal-switch", "checked"));
    assert!(!world.has_state("settings-agent-cursor-switch", "checked"));
    let name = world.name_of("settings-agent-cursor-switch");
    assert_eq!(name.as_deref(), Some("Cursor"));
    let folder = world.text_of("settings-agent-cursor-detail");
    assert_eq!(folder.as_deref(), Some("~/.cursor/skills"));
}

#[test]
fn with_no_agent_found_the_section_says_so() {
    let world = agents(Fixture::new().build());
    let none = world.text_of("settings-agents-none");
    assert_eq!(none.as_deref(), Some(NONE_FOUND));
}

#[test]
fn turning_one_on_blocks_under_the_strip_with_every_switch_disabled() {
    let mut world = agents(found());
    world.rt.click("settings-agent-cursor-switch");
    world.frame();
    let turning_on = Activity::TurningOn {
        agents: vec!["Cursor".to_owned()],
    };
    assert_eq!(world.rt.state.gate.running(), Some(&turning_on));
    for id in ["settings-agents-universal", "settings-agent-gemini-cli"] {
        assert!(world.disabled(&format!("{id}-switch")), "{id}");
    }
    // The test world's engine has no Cursor, so it refuses, and the switches come back.
    world.until("the change returns", |rt| {
        !matches!(rt.state.gate.change, Some(Change::Running(_)))
    });
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    world.frame();
    assert!(!world.disabled("settings-agent-gemini-cli-switch"));
}

#[test]
fn turning_one_off_saves_at_once_and_its_row_says_the_skills_stay() {
    let mut world = agents(found());
    world.rt.click("settings-agents-universal-switch");
    world.frame();
    assert!(world.rt.state.gate.attempt.is_some(), "it saves");
    assert!(world.rt.state.gate.change.is_none(), "without the strip");
    world.until("the save returns", |rt| rt.state.gate.attempt.is_none());
    let mut off = found();
    for agent in &mut off.agents {
        agent.chosen = false;
    }
    world.publish(off);
    let line = world.text_of("settings-agents-universal-detail");
    assert_eq!(line.as_deref(), Some(TURNED_OFF));
    assert!(!world.has_state("settings-agents-universal-switch", "checked"));
}

#[test]
fn the_switch_keeps_the_keyboards_focus_through_the_change_it_makes() {
    let mut world = agents(found());
    let key = "settings-agent-cursor-switch";
    world.rt.update(move |_, tx| tx.focus(key, true));
    world.frame();
    world.press(Key::Text(" ".to_owned()));
    assert!(world.rt.state.gate.running().is_some(), "Space turns it on");
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    world.pass(1.0);
    assert!(world.focus_within(key), "focus comes back to the switch");
}
