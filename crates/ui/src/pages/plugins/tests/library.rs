//! Library's and the sidebar's part in plugins: plugin skills among library skills on All skills,
//! "Also in <plugin>" on a shared slug, and the counts.

use super::{FSTACK, click, route, snapshot};
use crate::snapshot_query::fixture::id;
use crate::state::Route;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::PluginId;

/// The keys of the skills Library lists, in order.
fn entries(world: &World) -> Vec<String> {
    const KINDS: [&str; 2] = ["skill-row-", "plugin-skill-row-"];
    let of_a_kind = |key: &String| KINDS.iter().any(|kind| key.starts_with(kind));
    world.keys("").into_iter().filter(of_a_kind).collect()
}

#[test]
fn all_skills_lists_plugin_skills_among_library_skills_by_slug() {
    let world = World::showing(snapshot());
    let listed = entries(&world);
    let position = |key: &str| listed.iter().position(|shown| shown == key);
    let caveman = position(&format!("skill-row-{}", id("caveman")));
    let plugin_caveman = position("plugin-skill-row-caveman-caveman");
    let tdd = position(&format!("plugin-skill-row-{FSTACK}-tdd"));
    let release = position(&format!("skill-row-{}", id("release-notes")));
    assert!(
        caveman < plugin_caveman,
        "a library skill before a plugin's of its slug"
    );
    assert!(release < tdd, "by slug");
    let chip = world.help_of(&format!("plugin-chip-{FSTACK}-tdd"));
    assert_eq!(chip.as_deref(), Some("Managed by plugin fstack"));
    let agents = world.help_of(&format!("plugin-agents-{FSTACK}-tdd"));
    assert_eq!(agents.as_deref(), Some("Installed by plugin fstack"));
    let off = world.help_of("plugin-agents-caveman-caveman");
    assert_eq!(off.as_deref(), Some("Installed by plugin caveman · Off"));
}

#[test]
fn a_library_skill_sharing_a_plugin_skills_slug_says_also_in_the_plugin() {
    let mut world = World::showing(snapshot());
    let key = format!("also-in-{}", id("caveman"));
    assert!(world.shows_text("Also in caveman"));
    assert_eq!(
        world.help_of(&key).as_deref(),
        Some("Also in plugin caveman")
    );
    // The row hides its title, mark and all, from assistive technology; its description says it.
    let row = format!("skill-row-{}", id("caveman"));
    assert_eq!(
        world.description_of(&row).as_deref(),
        Some("Also in plugin caveman")
    );
    click(&mut world, &key);
    let caveman = Route::Plugin(PluginId("caveman".to_owned()));
    assert_eq!(
        route(&world),
        Some(caveman),
        "it opens the plugin, not the skill"
    );
}

#[test]
fn a_plugin_skills_row_opens_its_page_and_its_chip_and_agents_the_plugin() {
    let mut world = World::showing(snapshot());
    let fstack = PluginId(FSTACK.to_owned());
    click(&mut world, &format!("plugin-skill-row-{FSTACK}-tdd"));
    let page = Route::PluginSkill(fstack.clone(), "tdd".to_owned());
    assert_eq!(route(&world), Some(page));
    click(&mut world, "nav-library");
    click(&mut world, &format!("plugin-agents-{FSTACK}-tdd"));
    assert_eq!(route(&world), Some(Route::Plugin(fstack.clone())));
    click(&mut world, "nav-library");
    click(&mut world, &format!("plugin-chip-{FSTACK}-tdd"));
    assert_eq!(route(&world), Some(Route::Plugin(fstack)));
}

/// Presses Tab until focus is on the element keyed `key`, then Return; every stop on the way
/// must read to assistive technology as focused.
fn press_by_keyboard(world: &mut World, key: &str) {
    for _ in 0..64 {
        assert!(world.focus_announced(), "a stop takes focus unannounced");
        if world.focus_within(key) {
            world.press(Key::Enter);
            return;
        }
        world.press(Key::Tab);
    }
    panic!("Tab never reaches {key}");
}

#[test]
fn a_plugin_skill_rows_agents_open_its_plugin_by_keyboard() {
    let mut world = World::showing(snapshot());
    let agents = format!("plugin-agents-{FSTACK}-tdd");
    assert_eq!(
        world.name_of(&agents).as_deref(),
        Some("Open plugin fstack")
    );
    press_by_keyboard(&mut world, &agents);
    assert_eq!(
        route(&world),
        Some(Route::Plugin(PluginId(FSTACK.to_owned())))
    );
}

#[test]
fn the_segments_count_plugin_skills_active_while_their_plugin_is_on_somewhere() {
    let mut world = World::showing(snapshot());
    // Six library skills, two of them on nowhere, and three plugin skills, caveman's Off.
    let counts: Vec<String> = (0..3)
        .filter_map(|index| world.text_of(&format!("library-filter-count-{index}")))
        .collect();
    assert_eq!(counts, ["9", "6", "3"]);
    click(&mut world, "library-filter-inactive");
    let inactive = entries(&world);
    assert!(inactive.contains(&"plugin-skill-row-caveman-caveman".to_owned()));
    assert!(!inactive.contains(&format!("plugin-skill-row-{FSTACK}-tdd")));
}

#[test]
fn a_folder_tab_and_updates_list_no_plugin_skill() {
    let mut world = World::showing(snapshot());
    click(&mut world, "folder-web");
    assert!(
        entries(&world)
            .iter()
            .all(|key| !key.starts_with("plugin-skill-row-"))
    );
}

#[test]
fn the_sidebar_counts_plugin_skills_in_library_and_in_each_agent_that_loads_them() {
    let world = World::showing(snapshot());
    let row_shows = |row: &str, count: &str| {
        let inside = format!("/{row}/");
        let elements = world.rt.elements();
        let shown =
            |e: &rune::ElementInfo| e.path.contains(&inside) && e.text.as_deref() == Some(count);
        elements.iter().any(|e| !e.exiting && shown(e))
    };
    assert!(row_shows("nav-library", "9"));
    // Claude Code holds three library skills and loads fstack's two; caveman is Off there.
    assert!(row_shows("nav-agent-claude-code", "5"));
}
