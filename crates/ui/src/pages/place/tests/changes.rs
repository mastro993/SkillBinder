//! A workspace row's agents menu and its right-click menu, and the controls a missing folder
//! keeps inactive.

use super::{ATLAS, click, go, on, route};
use crate::snapshot_query::fixture::{Fixture, dirs, places};
use crate::state::Route;
use crate::testing::World;
use skillbinder_proto::WorkspaceTargets;

const AGENTS: &str = "workspace-agents-sql-review";
const ALL: &str = "workspace-agents-all";
const SHARED: &str = "workspace-agents-dir-.agents/skills";
const CLAUDE_DIR: &str = "workspace-agents-dir-.claude/skills";

/// The workspace `web`, which uses two folders, holding sql-review for `targets`.
fn web(targets: WorkspaceTargets) -> Fixture {
    places()
        .workspace("web", &[".agents/skills", ".claude/skills"])
        .ws_hold("web", "sql-review", targets)
}

/// The agents menu's ticked items: All agents, then the folders.
fn ticked(world: &World) -> [bool; 3] {
    [ALL, SHARED, CLAUDE_DIR].map(|key| world.has_state(key, "checked"))
}

fn named(world: &World, name: &str) -> bool {
    world.rt.find_by_role("button", name).is_ok()
}

#[test]
fn the_agents_menu_ticks_the_folders_holding_the_skill_and_stays_open_while_changes_save() {
    let mut world = on(
        web(WorkspaceTargets::AllAgents).build(),
        "nav-workspace-web",
    );
    assert!(named(&world, "Agents: All agents"));
    click(&mut world, AGENTS);
    assert_eq!(ticked(&world), [true, true, true]);
    let help = world.help_of(ALL);
    assert_eq!(help.as_deref(), Some("Includes agents added later"));
    click(&mut world, SHARED);
    assert!(world.rt.state.gate.attempt.is_some(), "it saves at once");
    assert!(world.shows(ALL), "the menu stays open");
    world.rt.update(|s, _| s.gate.attempt = None);
    world.publish(web(dirs(&[".claude/skills"])).build());
    assert_eq!(ticked(&world), [false, false, true]);
    assert!(named(&world, "Agents: Claude Code"));
}

#[test]
fn the_agents_menu_closes_once_its_skill_leaves_the_workspace() {
    let mut world = on(
        web(WorkspaceTargets::AllAgents).build(),
        "nav-workspace-web",
    );
    click(&mut world, AGENTS);
    let gone = places().workspace("web", &[".agents/skills", ".claude/skills"]);
    world.publish(gone.build());
    world.publish(web(WorkspaceTargets::AllAgents).build());
    assert!(!world.shows(ALL), "back again, it does not open by itself");
}

#[test]
fn a_missing_folder_keeps_every_control_inactive() {
    let snapshot = places().workspace("gone", &[".claude/skills"]).missing();
    let snapshot = snapshot.ws_hold("gone", "sql-review", WorkspaceTargets::AllAgents);
    let mut world = on(snapshot.build(), "nav-workspace-gone");
    let page = route(&world);
    assert!(matches!(page, Some(Route::Workspace(_))));
    for layout in ["list", "grid"] {
        click(&mut world, &format!("skill-list-view-{layout}"));
        for key in [AGENTS, "place-remove-sql-review"] {
            assert!(world.has_state(key, "disabled"), "{key} in {layout}");
            click(&mut world, key);
        }
        assert!(!world.shows(ALL));
        assert!(world.rt.state.gate.attempt.is_none(), "nothing saves");
        assert_eq!(route(&world), page, "a press opens nothing behind it");
    }
    go(&mut world, ATLAS);
    assert!(!world.has_state("place-remove-release-notes", "disabled"));
}

#[test]
fn the_agents_button_names_every_folder_once_its_logos_run_out() {
    let used = [
        ".agents/skills",
        ".claude/skills",
        ".cline/skills",
        ".cursor/skills",
        ".windsurf/skills",
    ];
    let holding = |count: usize| {
        let web = places()
            .agent("cline", "Cline", used[2], used[2], true)
            .agent("windsurf", "Windsurf", used[4], used[4], true)
            .workspace("web", &used)
            .ws_hold("web", "sql-review", dirs(&used[..count]));
        on(web.build(), "nav-workspace-web")
    };
    assert_eq!(
        holding(4).help_of("workspace-agents-logos-sql-review"),
        None
    );
    let help = holding(5).help_of("workspace-agents-logos-sql-review");
    let names = help.as_deref().map(|names| names.split(", ").count());
    assert_eq!(names, Some(5), "{help:?}");
}

#[test]
fn a_rows_menu_leaves_the_active_preset_to_library() {
    let mut world = on(places().build(), ATLAS);
    let Some((x, y)) = world.rt.find("skill-row-release-notes") else {
        panic!("release-notes shows");
    };
    world.rt.secondary_down(x, y);
    world.rt.secondary_up(x, y);
    world.frame();
    assert!(world.shows("move-to-folder"));
    assert!(!world.shows("toggle-active"));
}
