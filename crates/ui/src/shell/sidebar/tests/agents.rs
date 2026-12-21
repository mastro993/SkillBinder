//! The Agents section: Universal first, then your agents by name, each with its count.

use super::row_shows;
use crate::snapshot_query::fixture::{Fixture, agents};
use crate::state::Route;
use crate::testing::World;

fn top(world: &World, key: &str) -> f32 {
    let elements = world.rt.elements();
    let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
    found.map_or_else(|| panic!("{key} shows"), |element| element.rect[1])
}

/// The snapshot lists agents by name, as the engine does. Codex reads the Universal directory;
/// Claude Code and Cursor are yours, Windsurf is not. The active preset holds pdf for Claude
/// Code and Codex.
fn yours() -> Fixture {
    Fixture::new()
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .agent("codex", "Codex", ".agents/skills", ".agents/skills", true)
        .agent("cursor", "Cursor", ".cursor/skills", ".cursor/skills", true)
        .agent(
            "windsurf",
            "Windsurf",
            ".windsurf/skills",
            ".windsurf/skills",
            false,
        )
        .skill("pdf", "Read PDFs.", None)
        .hold("pdf", "default", agents(&["claude-code", "codex"]))
}

#[test]
fn universal_comes_first_then_your_agents_by_name_with_their_counts() {
    let mut world = World::showing(yours().build());
    let universal = top(&world, "nav-universal");
    let claude = top(&world, "nav-agent-claude-code");
    assert!(universal < claude, "Universal comes first");
    assert!(claude < top(&world, "nav-agent-cursor"), "then by name");
    assert!(!world.shows("nav-agent-windsurf"), "only your agents show");
    assert!(row_shows(&world, "nav-universal", "1"));
    assert!(row_shows(&world, "nav-agent-claude-code", "1"));
    assert!(row_shows(&world, "nav-agent-cursor", "0"));
    world.rt.click("nav-agent-cursor");
    world.frame();
    let route = world
        .rt
        .state
        .window
        .as_ref()
        .map(|w| w.nav.route().clone());
    assert_eq!(route, Some(Route::Agent("cursor".into())));
}

#[test]
fn without_agents_the_section_does_not_show() {
    let world = World::showing(Fixture::new().build());
    assert!(!world.shows("section-Agents"));
    assert!(world.shows("section-Presets"));
}
