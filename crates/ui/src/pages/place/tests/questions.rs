//! What unticking a skill's last folder asks (ADR 0007).

use super::{click, on};
use crate::snapshot_query::fixture::{dirs, places};
use crate::testing::World;

const AGENTS: &str = "workspace-agents-release-notes";
const LAST: &str = "workspace-agents-dir-.claude/skills";
const ASKS: &str = "remove-skill-dialog";

/// Opens release-notes' agents menu in a workspace and unticks its last folder.
fn untick_the_last_folder() -> World {
    let web = places()
        .workspace("web", &[".agents/skills", ".claude/skills"])
        .ws_hold("web", "release-notes", dirs(&[".claude/skills"]));
    let mut world = on(web.build(), "nav-workspace-web");
    click(&mut world, AGENTS);
    click(&mut world, LAST);
    world
}

fn saving(world: &World) -> bool {
    world.rt.state.gate.attempt.is_some()
}

#[test]
fn unticking_the_last_folder_asks_and_cancel_keeps_the_skill() {
    let mut world = untick_the_last_folder();
    assert!(world.shows(ASKS) && !world.shows(LAST), "the menu closes");
    assert!(world.shows_text("Remove release-notes from web?"));
    assert!(!saving(&world), "nothing changes before the answer");
    click(&mut world, "remove-skill-cancel");
    assert!(!world.shows(ASKS) && !saving(&world));
    assert!(world.focus_within(AGENTS));
}

#[test]
fn remove_closes_the_question_and_removes_the_skill_as_delete_does() {
    let mut world = untick_the_last_folder();
    click(&mut world, "remove-skill-confirm");
    assert!(!world.shows(ASKS) && saving(&world));
}
