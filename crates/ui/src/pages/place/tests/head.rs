//! A page's head, its header's actions, and its toolbar in a narrow window.

use super::{ATLAS, CLAUDE, UNIVERSAL, go, linked, on};
use crate::snapshot_query::fixture::places;
use crate::testing::World;

#[test]
fn a_head_names_the_place_and_its_directory() {
    let mut world = on(places().build(), ATLAS);
    assert_eq!(world.text_of("page-name").as_deref(), Some("atlas-web"));
    let path = world.text_of("page-path");
    assert_eq!(path.as_deref(), Some("~/code/atlas-web"));
    assert!(!world.shows("agent-members"));
    assert!(
        !world.shows("agent-preset-chip"),
        "a workspace has no preset"
    );
    go(&mut world, CLAUDE);
    assert_eq!(world.text_of("page-name").as_deref(), Some("Claude Code"));
    assert_eq!(
        world.text_of("page-path").as_deref(),
        Some("~/.claude/skills")
    );
    assert!(!world.shows("agent-members"), "no other agent reads it");
    let preset = world.help_of("agent-preset-chip");
    assert_eq!(preset.as_deref(), Some("Saved to Default"));
}

#[test]
fn a_shared_directorys_head_stacks_the_agents_that_read_it() {
    let mut world = on(linked().build(), UNIVERSAL);
    let members = world.help_of("agent-members");
    assert_eq!(members.as_deref(), Some("Used by Amp, Codex, Zed"));
    go(&mut world, "nav-agent-zed");
    let others = world.help_of("agent-members");
    assert_eq!(others.as_deref(), Some("Shared with Amp, Codex"));
}

#[test]
fn a_long_path_ends_before_the_headers_actions() {
    let mut snapshot = places().build();
    snapshot.workspaces[0].path = format!("/srv/{}", "checkouts/".repeat(40));
    let world = on(snapshot, ATLAS);
    let ends = right(&world, "page-path");
    assert!(ends <= rect(&world, "add-skill")[0], "{ends}");
}

#[test]
fn the_toolbar_fits_its_page_at_every_window_width() {
    let mut world = on(places().build(), ATLAS);
    for width in (860..=1180).step_by(10) {
        world.rt.set_viewport((width as f32, 728.0), 1.0);
        world.frame();
        world.frame();
        let ends = right(&world, "skill-list-view");
        let page = right(&world, "place");
        assert!(
            ends <= page + 0.5,
            "at {width} it ends at {ends}, past {page}"
        );
    }
    assert!(world.shows("place-filter"), "the widest shows the segments");
}

fn rect(world: &World, key: &str) -> [f32; 4] {
    let shown = world.rt.elements();
    let found = shown.iter().find(|e| e.key.as_deref() == Some(key));
    found.map_or_else(|| panic!("{key} shows"), |e| e.rect)
}

fn right(world: &World, key: &str) -> f32 {
    let [left, _, width, _] = rect(world, key);
    left + width
}
