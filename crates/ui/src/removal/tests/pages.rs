//! Delete and Undo on the pages' rows. The engine behind a fixture snapshot holds no skill, so a
//! test lands each removal itself, as the engine would.

use super::super::{plan, removed};
use super::{claude, preset, workspace};
use crate::place::Place;
use crate::snapshot_query::fixture::{Fixture, agents, dirs, id};
use crate::testing::World;
use crate::toasts::Toast;
use skillbinder_proto::{AppSnapshot, WorkspaceId};

const DELETE: &str = "place-remove-review";
const ROW: &str = "skill-row-review";

/// Claude Code, and the workspace `app` it reads.
fn yours() -> Fixture {
    Fixture::new()
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .skill("review", "", None)
        .workspace("app", &[".claude/skills"])
}

fn app() -> Place {
    Place::Workspace(WorkspaceId("app".to_owned()))
}

/// The app showing `snapshot` on the page the sidebar row keyed `nav` opens.
fn on(snapshot: AppSnapshot, nav: &str) -> World {
    let mut world = World::showing(snapshot);
    world.rt.click(nav);
    world.frame();
    world
}

fn saving(world: &World) -> bool {
    world.rt.state.gate.attempt.is_some()
}

/// Presses Delete on review's row on `place`'s page and lands the removal, which leaves `after`.
fn delete(world: &mut World, place: &Place, after: AppSnapshot) {
    let Some(removal) = plan(&world.rt.state.snapshot, place, &id("review")) else {
        panic!("{place:?} holds review");
    };
    world.rt.click(DELETE);
    world.frame();
    assert!(saving(world), "it saves at once, without a question");
    world.rt.update(move |s, _| {
        s.gate.attempt = None;
        if let Some(window) = &mut s.window {
            removed(window, removal, &id("review"));
        }
    });
    world.publish(after);
}

fn undo(world: &mut World) {
    world.rt.click_by_role("button", "Undo");
    world.frame();
}

fn toast(world: &World) -> Option<&Toast> {
    world.rt.state.window.as_ref()?.toast.as_ref()
}

#[test]
fn delete_on_a_workspaces_row_offers_undo_which_saves_its_folders_again() {
    let held = || yours().ws_hold("app", "review", dirs(&[".claude/skills"]));
    let mut world = on(held().build(), "nav-workspace-app");
    let help = world.help_of(DELETE);
    assert_eq!(help.as_deref(), Some("Remove from app"));
    delete(&mut world, &app(), yours().build());
    assert!(!world.shows(ROW));
    let message = world.text_of("toast-message");
    assert_eq!(message.as_deref(), Some("Removed review"));
    let before = workspace("app", "review", Some(dirs(&[".claude/skills"])));
    assert_eq!(toast(&world).and_then(Toast::undo), Some(&before));
    undo(&mut world);
    assert!(saving(&world), "Undo saves at once");
    assert!(!world.shows("toast"), "and closes the toast");
    world.publish(held().build());
    assert!(world.shows(ROW));
}

#[test]
fn delete_on_an_agents_row_offers_undo_which_saves_the_presets_choice_again() {
    let held = || yours().hold("review", "default", agents(&["claude-code"]));
    let mut world = on(held().build(), "nav-agent-claude-code");
    let help = world.help_of(DELETE);
    assert_eq!(help.as_deref(), Some("Remove from Claude Code"));
    delete(&mut world, &claude(), yours().build());
    assert!(!world.shows(ROW));
    let before = preset("default", "review", agents(&["claude-code"]));
    assert_eq!(toast(&world).and_then(Toast::undo), Some(&before));
    undo(&mut world);
    assert!(saving(&world));
}

#[test]
fn undo_waits_while_anything_blocks() {
    let held = yours().ws_hold("app", "review", dirs(&[".claude/skills"]));
    let mut world = on(held.build(), "nav-workspace-app");
    delete(&mut world, &app(), yours().build());
    let mut updating = yours().build();
    updating.updating = Some((0, 2));
    world.publish(updating);
    undo(&mut world);
    assert!(!saving(&world));
    assert!(world.shows("toast"), "the toast stays for another try");
    world.publish(yours().build());
    undo(&mut world);
    assert!(saving(&world) && !world.shows("toast"));
}
