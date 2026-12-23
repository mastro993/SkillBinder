mod pages;

use super::*;
use crate::snapshot_query::fixture::{Fixture, agents, dirs, id, preset_id};

/// Amp and Codex read `~/.agents/skills`, Claude Code and Cursor their own directories.
fn fixture() -> Fixture {
    Fixture::new()
        .agent("amp", "Amp", ".agents/skills", ".agents/skills", true)
        .agent("codex", "Codex", ".agents/skills", ".agents/skills", true)
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .agent("cursor", "Cursor", ".agents/skills", ".cursor/skills", true)
}

fn claude() -> Place {
    Place::Agent("claude-code".to_owned())
}

fn preset(id: &str, skill: &str, targets: Targets) -> Choice {
    Choice::Preset {
        id: preset_id(id),
        skill: SkillId(skill.to_owned()),
        targets,
    }
}

fn workspace(name: &str, skill: &str, targets: Option<WorkspaceTargets>) -> Choice {
    Choice::Workspace {
        id: WorkspaceId(name.to_owned()),
        skill: id(skill),
        targets,
    }
}

/// What removing `skill` from `place` saves.
fn saved(snapshot: &AppSnapshot, place: &Place, skill: &str) -> Option<Choice> {
    plan(snapshot, place, &id(skill)).map(|removal| removal.saved)
}

#[test]
fn removing_from_all_agents_keeps_your_other_agents() {
    let snapshot = fixture()
        .agent("zed", "Zed", ".zed/skills", ".zed/skills", false)
        .skill("review", "", None)
        .hold("review", "default", Targets::AllAgents)
        .build();
    let removal = plan(&snapshot, &claude(), &id("review"));
    let others = agents(&["amp", "codex", "cursor"]);
    let expected = Removal {
        saved: preset("default", "review", others),
        undo: preset("default", "review", Targets::AllAgents),
    };
    assert_eq!(
        removal,
        Some(expected),
        "an agent that is not yours never joins the list"
    );
}

#[test]
fn removing_a_shared_directory_drops_all_its_agents_together() {
    let held = agents(&["amp", "claude-code", "cursor"]);
    let snapshot = fixture()
        .linked(".agents/skills")
        .skill("review", "", None)
        .hold("review", "default", held)
        .build();
    let left = preset("default", "review", agents(&["claude-code"]));
    assert_eq!(saved(&snapshot, &Place::Universal, "review"), Some(left));
}

#[test]
fn removing_the_only_directory_leaves_an_empty_list_and_keeps_other_agents() {
    let snapshot = fixture()
        .skill("review", "", None)
        .hold("review", "default", agents(&["claude-code"]))
        .skill("kept", "", None)
        .hold("kept", "default", agents(&["claude-code", "zed"]))
        .build();
    let none = preset("default", "review", agents(&[]));
    assert_eq!(saved(&snapshot, &claude(), "review"), Some(none));
    let zed = preset("default", "kept", agents(&["zed"]));
    assert_eq!(saved(&snapshot, &claude(), "kept"), Some(zed));
}

#[test]
fn a_skill_the_place_does_not_hold_is_never_added() {
    let snapshot = fixture()
        .preset("frontend", "Frontend")
        .skill("codex-only", "", None)
        .hold("codex-only", "default", agents(&["codex"]))
        .skill("elsewhere", "", None)
        .hold("elsewhere", "frontend", Targets::AllAgents)
        .workspace("app", &[".claude/skills"])
        .build();
    let app = Place::Workspace(WorkspaceId("app".to_owned()));
    for (place, skill) in [
        (claude(), "codex-only"),
        (claude(), "elsewhere"),
        (claude(), "gone"),
        (app, "elsewhere"),
    ] {
        assert_eq!(saved(&snapshot, &place, skill), None, "{skill}");
    }
}

#[test]
fn undo_restores_a_workspaces_choice_while_its_folder_and_skill_remain() {
    let app = Fixture::new()
        .skill("review", "", None)
        .workspace("app", &[".claude/skills"]);
    let missing = Fixture::new()
        .skill("review", "", None)
        .workspace("app", &[".claude/skills"])
        .missing()
        .build();
    let app = app.build();
    let choice = |name, skill| workspace(name, skill, Some(dirs(&[".claude/skills"])));
    assert!(choice("app", "review").fits(&app));
    assert!(!choice("gone", "review").fits(&app));
    assert!(!choice("app", "gone").fits(&app));
    assert!(
        !choice("app", "review").fits(&missing),
        "the engine would refuse a missing folder"
    );
}

#[test]
fn undo_restores_a_presets_choice_while_that_preset_and_skill_remain() {
    let snapshot = Fixture::new()
        .preset("frontend", "Frontend")
        .skill("review", "", None)
        .build();
    let fits = |id, skill| preset(id, skill, Targets::AllAgents).fits(&snapshot);
    assert!(fits("frontend", "review"), "an inactive preset takes it");
    assert!(!fits("deleted", "review"));
    assert!(!fits("default", "gone"));
}
