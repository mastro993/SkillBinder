//! A page's head and its header's actions.

use super::{ATLAS, CLAUDE, UNIVERSAL, go, linked, on};
use crate::snapshot_query::fixture::places;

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
    let shown = world.rt.elements();
    let rect = |key: &str| {
        let found = shown.iter().find(|e| e.key.as_deref() == Some(key));
        found.map_or_else(|| panic!("{key} shows"), |e| e.rect)
    };
    let [left, _, width, _] = rect("page-path");
    assert!(left + width <= rect("add-skill")[0], "{left} + {width}");
}
