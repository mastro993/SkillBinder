//! Delete on the pages' rows, its Undo, and what it asks about a copy edited in place. The engine
//! behind a fixture snapshot holds no skill, so a test lands each removal itself, as the engine
//! would.

use super::super::{plan, removed};
use super::{claude, preset, workspace};
use crate::dialogs::copies_review::library_copies;
use crate::dialogs::copy_changed;
use crate::place::Place;
use crate::snapshot_query::fixture::{Fixture, HOME, agents, dirs, id};
use crate::testing::World;
use crate::toasts::Toast;
use rune::Key;
use skillbinder_proto::{AppSnapshot, CopyState, ManagedCopy, WorkspaceId};

const DELETE: &str = "place-remove-review";
const ROW: &str = "skill-row-review";
const CHANGED: &str = "copy-changed-dialog";
const REVIEW: &str = "copies-review-dialog";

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
    let copies = library_copies(&after).to_vec();
    world.rt.update(move |s, _| {
        s.gate.attempt = None;
        if let Some(window) = &mut s.window {
            removed(window, removal, id("review"), &copies);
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

/// `app` without review, whose edited copy in `app` a removal left, and whose copy in Claude
/// Code's own directory differs when `conflict`.
fn left(conflict: bool) -> AppSnapshot {
    let mut snapshot = yours().build();
    let in_app = snapshot.workspaces[0].paths[".claude/skills"].clone();
    let copy = |directory, state| ManagedCopy {
        skill: id("review"),
        directory,
        state,
    };
    let edited = copy(in_app, CopyState::Edited { active: false });
    let own = copy(format!("{HOME}/.claude/skills"), CopyState::Conflict);
    if let Some(library) = &mut snapshot.library {
        library.copies = vec![edited];
        library.copies.extend(conflict.then_some(own));
    }
    snapshot
}

/// Deletes review from `app`, which leaves `after`.
fn delete_edited(after: AppSnapshot) -> World {
    let held = yours().ws_hold("app", "review", dirs(&[".claude/skills"]));
    let mut world = on(held.build(), "nav-workspace-app");
    delete(&mut world, &app(), after);
    world
}

#[test]
fn a_removal_that_leaves_an_edited_copy_asks_keep_or_remove_and_offers_no_undo() {
    for answer in ["changed-keep", "changed-remove"] {
        let mut world = delete_edited(left(false));
        assert!(world.shows(CHANGED));
        assert!(world.shows_text("You changed this skill here"));
        let detail = world.text_of("changed-detail");
        assert_eq!(detail.as_deref(), Some("review · app · Claude Code"));
        assert!(!world.shows("toast"));
        world.rt.click(answer);
        world.frame();
        assert!(saving(&world), "{answer} saves");
        assert!(world.disabled("changed-keep") && world.disabled("changed-remove"));
        world.rt.update(|s, _| {
            s.gate.attempt = None;
            copy_changed::answered(s, &Ok(()));
        });
        world.publish(yours().build());
        assert!(!world.shows(CHANGED) && !world.shows(REVIEW));
    }
}

#[test]
fn the_question_wraps_a_place_longer_than_the_dialog() {
    let height = |name: &str| {
        let held = yours().ws_hold("app", "review", dirs(&[".claude/skills"]));
        let (mut held, mut after) = (held.build(), left(false));
        for snapshot in [&mut held, &mut after] {
            snapshot.workspaces[0].name = name.to_owned();
        }
        let mut world = on(held, "nav-workspace-app");
        delete(&mut world, &app(), after);
        let shown = world.rt.elements().into_iter();
        let mut detail = shown.filter(|e| e.key.as_deref() == Some("changed-detail"));
        detail.next().map_or(0.0, |e| e.rect[3])
    };
    let long = "a workspace whose name is long ".repeat(6);
    assert!(height(&long) > height("app"));
}

#[test]
fn an_edited_copy_left_unanswered_does_not_ask_again_by_itself() {
    let mut world = delete_edited(left(false));
    world.press(Key::Escape);
    world.frame();
    assert!(!world.shows(CHANGED) && !world.shows(REVIEW));
}

#[test]
fn another_copy_that_asks_waits_for_the_question_to_close() {
    let mut world = delete_edited(left(true));
    assert!(world.shows(CHANGED) && !world.shows(REVIEW));
    world.press(Key::Escape);
    world.frame();
    assert!(world.shows(REVIEW));
}

#[test]
fn the_question_closes_once_its_copy_no_longer_asks() {
    let mut world = delete_edited(left(false));
    world.publish(yours().build());
    assert!(!world.shows(CHANGED));
}

#[test]
fn return_presses_the_focused_delete() {
    let held = yours().ws_hold("app", "review", dirs(&[".claude/skills"]));
    let mut world = on(held.build(), "nav-workspace-app");
    world.rt.update(|_, tx| tx.focus(DELETE, true));
    world.frame();
    world.press(Key::Enter);
    assert!(saving(&world));
}
