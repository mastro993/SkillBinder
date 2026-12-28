//! The pages on the development world's places in small ([`places`]).

mod add;
mod changes;
mod head;
mod ignoring;
mod questions;

use crate::snapshot_query::fixture::{At, Fixture, HOME, agents, id, places, preset_id};
use crate::state::Route;
use crate::testing::World;
use rune::{ElementInfo, Key};
use skillbinder_proto::{
    AppSnapshot, CopyState, ManagedCopy, Overlap, Targets, WorkspaceId, WorkspaceTargets,
};

const ATLAS: &str = "nav-workspace-atlas-web";
const ORBIT: &str = "nav-workspace-orbit-api";
const DOCS: &str = "nav-workspace-docs-site";
const CLAUDE: &str = "nav-agent-claude-code";
const CURSOR: &str = "nav-agent-cursor";
const UNIVERSAL: &str = "nav-universal";

/// The app showing `snapshot` on the page the sidebar row keyed `nav` opens.
fn on(snapshot: AppSnapshot, nav: &str) -> World {
    let mut world = World::showing(snapshot);
    go(&mut world, nav);
    world
}

fn go(world: &mut World, nav: &str) {
    world.rt.click(nav);
    world.frame();
}

fn click(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

fn search(world: &mut World, words: &str) {
    world.rt.click_by_role("textbox", "Search");
    world.rt.paste(words);
    world.frame();
}

/// The keys of the entries listed, in order.
fn entries(world: &World) -> Vec<String> {
    const KINDS: [&str; 6] = [
        "skill-row-",
        "skill-card-",
        "plugin-skill-row-",
        "plugin-skill-card-",
        "found-row-",
        "found-tile-",
    ];
    let of_a_kind = |key: &String| KINDS.iter().any(|kind| key.starts_with(kind));
    world.keys("").into_iter().filter(of_a_kind).collect()
}

fn segments(world: &World) -> Vec<String> {
    let counts = (0..4).map(|index| world.text_of(&format!("place-filter-count-{index}")));
    counts.map(Option::unwrap_or_default).collect()
}

fn route(world: &World) -> Option<Route> {
    let window = world.rt.state.window.as_ref();
    window.map(|window| window.nav.route().clone())
}

/// Release notes' copy in the directory `resolved`, edited in place.
fn edited(snapshot: &mut AppSnapshot, resolved: &str) {
    let copy = ManagedCopy {
        directory: resolved.to_owned(),
        skill: id("release-notes"),
        state: CopyState::Edited { active: true },
    };
    if let Some(library) = &mut snapshot.library {
        library.copies.push(copy);
    }
}

#[test]
fn a_workspaces_page_lists_what_is_on_and_found_there_by_slug_with_its_counts() {
    let world = on(places().build(), ATLAS);
    assert_eq!(
        entries(&world),
        [
            "found-row-component-patterns",
            "found-row-legacy-lint",
            "skill-row-release-notes",
        ]
    );
    assert_eq!(segments(&world), ["3", "1", "1", "1"]);
    let updates = world.text_of("place-filter-updates-count");
    assert_eq!(updates.as_deref(), Some("0"));
    let elements = world.rt.elements();
    let tags = elements.iter().filter(|e| e.key.as_deref() == Some("tag"));
    let tags: Vec<_> = tags.filter(|e| !e.exiting).collect();
    let tags: Vec<_> = tags.iter().filter_map(|e| e.text.as_deref()).collect();
    assert_eq!(tags, ["Not in library", "Ignored"], "folders are Library's");
    let places = elements
        .iter()
        .filter(|e| e.key.as_deref() == Some("where"));
    let places: Vec<_> = places.filter_map(|e| e.text.as_deref()).collect();
    assert_eq!(places, [".claude/skills", ".claude/skills"]);
}

#[test]
fn an_agents_page_lists_only_its_directorys_skills_and_its_plugins_read_only() {
    let world = places().plugin("fstack", &["tdd"], false).build();
    let mut world = on(world, CLAUDE);
    let listed = [
        "found-row-broken-frontmatter",
        "skill-row-commit-messages",
        "skill-row-release-notes",
        "skill-row-sql-review",
        "plugin-skill-row-fstack-tdd",
    ];
    assert_eq!(entries(&world), listed);
    let managed = world.help_of("plugin-chip-fstack-tdd");
    assert_eq!(managed.as_deref(), Some("Managed by plugin fstack"));
    click(&mut world, "found-row-broken-frontmatter");
    let claude = Some(Route::Agent("claude-code".to_owned()));
    assert_eq!(route(&world), claude, "a found skill opens no page");
    click(&mut world, "plugin-skill-row-fstack-tdd");
    let tdd = Route::PluginSkill(
        skillbinder_proto::PluginId("fstack".to_owned()),
        "tdd".to_owned(),
    );
    assert_eq!(
        route(&world),
        Some(tdd),
        "a plugin skill opens its own page"
    );
    world.rt.state.navigate(crate::state::Nav::back);
    world.frame();
    assert_eq!(route(&world), claude);
    go(&mut world, CURSOR);
    assert_eq!(entries(&world), ["skill-row-sql-review"], "no plugin there");
    click(&mut world, "skill-row-sql-review");
    assert_eq!(route(&world), Some(Route::Skill(id("sql-review"))));
}

#[test]
fn universal_lists_the_shared_directorys_skills() {
    let world = on(places().build(), UNIVERSAL);
    assert_eq!(entries(&world), ["skill-row-api-design"]);
    assert_eq!(segments(&world), ["1", "1", "0", "0"]);
}

#[test]
fn list_and_grid_show_the_same_entries_on_every_page() {
    let world = places().plugin("fstack", &["tdd"], false).build();
    let mut world = on(world, CLAUDE);
    click(&mut world, "skill-list-view-grid");
    assert_eq!(
        entries(&world),
        [
            "found-tile-broken-frontmatter",
            "skill-card-commit-messages",
            "skill-card-release-notes",
            "skill-card-sql-review",
            "plugin-skill-card-fstack-tdd",
        ]
    );
    go(&mut world, UNIVERSAL);
    assert_eq!(entries(&world), ["skill-card-api-design"]);
}

#[test]
fn a_long_slug_gives_way_to_its_chip_inside_the_tile() {
    let slug = "component-patterns-for-every-page";
    let at = [At::Workspace("atlas-web", ".claude/skills")];
    let mut world = on(places().found(slug, "", &at).build(), ATLAS);
    click(&mut world, "skill-list-view-grid");
    let shown = world.rt.elements();
    let tile = format!("found-tile-{slug}");
    let Some(tile) = shown.iter().find(|e| e.key.as_ref() == Some(&tile)) else {
        panic!("{slug} has a tile");
    };
    let right = |e: &ElementInfo| e.rect[0] + e.rect[2];
    let inside = shown.iter().filter(|e| e.path.starts_with(&tile.path));
    let furthest = inside.map(right).fold(0.0, f32::max);
    assert!(furthest <= right(tile), "{furthest} > {}", right(tile));
}

#[test]
fn a_long_plugin_name_is_cut_short_before_it_takes_its_skills_name() {
    let plugin = "operations-handbooks-for-the-platform-team";
    let skill = "test-driven-development";
    let mut world = on(places().plugin(plugin, &[skill], false).build(), CLAUDE);
    click(&mut world, "skill-list-view-grid");
    let shown = world.rt.elements();
    let rect = |key: String| {
        let found = shown.iter().find(|e| e.key.as_ref() == Some(&key));
        found.map_or([f32::NAN; 4], |e| e.rect)
    };
    let tile = rect(format!("plugin-skill-card-{plugin}-{skill}"));
    let chip = rect(format!("plugin-chip-{plugin}-{skill}"));
    let name = shown.iter().find(|e| e.text.as_deref() == Some(skill));
    assert!(chip[0] + chip[2] <= tile[0] + tile[2], "it ends inside");
    assert!(name.is_some_and(|e| e.rect[2] >= tile[2] / 3.0));
}

#[test]
fn the_search_and_the_filters_follow_from_page_to_page_and_clear_together() {
    let mut world = on(places().build(), ATLAS);
    click(&mut world, "place-filter-not-in-library");
    assert_eq!(entries(&world), ["found-row-component-patterns"]);
    go(&mut world, ORBIT);
    assert_eq!(entries(&world), ["found-row-db-migrations"]);
    search(&mut world, "zzz");
    assert!(entries(&world).is_empty());
    let title = world.text_of("skill-list-no-match-title");
    assert_eq!(title.as_deref(), Some("No skills match"));
    go(&mut world, ATLAS);
    assert!(world.shows("skill-list-no-match"), "the search came along");
    click(&mut world, "skill-list-clear-filters");
    assert_eq!(entries(&world).len(), 3);
    click(&mut world, "place-filter-updates");
    assert!(world.shows("skill-list-no-match"), "no update is on there");
}

#[test]
fn a_page_with_nothing_on_says_so_first_and_only_in_a_list_nothing_narrows() {
    let mut world = on(places().build(), ORBIT);
    let line = world.text_of("nothing-on");
    assert_eq!(line.as_deref(), Some("No skills on in orbit-api"));
    click(&mut world, "skill-list-view-grid");
    assert!(!world.shows("nothing-on"), "a grid has no first line");
    click(&mut world, "skill-list-view-list");
    search(&mut world, "db");
    assert!(!world.shows("nothing-on"));
    assert_eq!(entries(&world), ["found-row-db-migrations"]);
}

#[test]
fn a_page_with_nothing_to_list_says_so_without_a_toolbar() {
    let snapshot = places().agent("zed", "Zed", ".zed/skills", ".zed/skills", true);
    let mut world = on(snapshot.build(), DOCS);
    let title = world.text_of("workspace-empty-title");
    assert_eq!(title.as_deref(), Some("No skills in docs-site"));
    let description = world.text_of("workspace-empty-description");
    assert_eq!(description.as_deref(), Some("No agents here yet"));
    assert!(!world.shows("skill-list-toolbar"));
    go(&mut world, "nav-agent-zed");
    let title = world.text_of("agent-empty-title");
    assert_eq!(title.as_deref(), Some("No skills on for Zed"));
    assert!(!world.shows("skill-list-toolbar"));
}

#[test]
fn a_workspace_whose_folder_is_missing_says_so_over_its_list() {
    let snapshot = places().workspace("gone", &[".claude/skills"]).missing();
    let snapshot = snapshot.ws_hold("gone", "sql-review", WorkspaceTargets::AllAgents);
    let mut world = on(snapshot.build(), "nav-workspace-gone");
    let note = world.text_of("workspace-missing");
    assert_eq!(note.as_deref(), Some("The workspace folder is missing."));
    assert_eq!(entries(&world), ["skill-row-sql-review"]);
    go(&mut world, ATLAS);
    assert!(!world.shows("workspace-missing"));
}

#[test]
fn a_row_marks_an_overlap_and_an_edited_copy_with_who_reads_it() {
    let mut snapshot = places().build();
    let atlas = &mut snapshot.workspaces[0];
    let release = id("release-notes");
    atlas.overlaps.insert(release.clone(), Overlap::Twice);
    let in_atlas = format!("{HOME}/code/atlas-web/.claude/skills");
    edited(&mut snapshot, &in_atlas);
    let mut world = World::showing(snapshot.clone());
    // The review of the edited copy opens by itself.
    world.press(Key::Escape);
    go(&mut world, ATLAS);
    let overlap = world.help_of("overlap-release-notes");
    assert_eq!(overlap.as_deref(), Some("Also in your agents\nClaude Code"));
    let changed = world.help_of("edited-release-notes");
    assert_eq!(changed.as_deref(), Some("Changed here\nClaude Code"));
    go(&mut world, CLAUDE);
    assert!(!world.shows("overlap-release-notes"));
    assert!(
        !world.shows("edited-release-notes"),
        "that copy is atlas-web's"
    );
    if let Some(library) = &mut snapshot.library {
        library.copies.clear();
        let mut skills = library.library.skills.iter_mut();
        if let Some(skill) = skills.find(|skill| skill.id == release) {
            skill
                .presets
                .insert(preset_id("default"), Targets::AllAgents);
        }
    }
    edited(&mut snapshot, &format!("{HOME}/.claude/skills"));
    world.publish(snapshot);
    world.press(Key::Escape);
    let changed = world.help_of("edited-release-notes");
    assert_eq!(changed.as_deref(), Some("Changed here\nClaude Code"));
    go(&mut world, ATLAS);
    let overlap = world.help_of("overlap-release-notes");
    assert_eq!(overlap.as_deref(), Some("Also in your agents\nAll agents"));
}

#[test]
fn a_page_whose_place_is_gone_leads_to_library() {
    let mut world = on(places().build(), ATLAS);
    let mut without = places().build();
    let atlas = WorkspaceId("atlas-web".to_owned());
    without.workspaces.retain(|workspace| workspace.id != atlas);
    world.publish(without);
    assert_eq!(route(&world), Some(Route::Library));
}

/// Two universal agents, and Zed whose directory links to theirs.
fn linked() -> Fixture {
    Fixture::new()
        .agent("amp", "Amp", ".agents/skills", ".agents/skills", true)
        .agent("codex", "Codex", ".agents/skills", ".agents/skills", true)
        .agent("zed", "Zed", ".zed/skills", ".zed/skills", true)
        .linked(".agents/skills")
        .skill("pdf", "Read PDFs.", None)
        .hold("pdf", "default", agents(&["amp"]))
}
