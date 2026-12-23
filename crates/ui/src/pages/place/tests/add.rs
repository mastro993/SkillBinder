//! Add skill in a page's header, with its menu, and in its empty state.

use super::ignoring::{ignoring, land};
use super::{ATLAS, CLAUDE, DOCS, click, go, on, search, segments};
use crate::snapshot_query::fixture::places;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::{AppSnapshot, SyncAction};

const ADD: &str = "add-skill";
const MENU: &str = "add-skill-menu";
const PICKER: &str = "skill-picker-dialog";
const HALVES: [&str; 2] = [ADD, MENU];
const IMPORT_FOUND: &str = "add-import-found";
const IGNORE_FOUND: &str = "add-ignore-found";

/// Presses `item` in the header's menu.
fn choose(world: &mut World, item: &str) {
    click(world, MENU);
    click(world, item);
    world.pass(0.5);
}

/// atlas-web's page while Update all runs.
fn updating() -> AppSnapshot {
    let mut snapshot = places().build();
    snapshot.updating = Some((0, 2));
    snapshot
}

#[test]
fn both_halves_and_the_empty_state_open_the_picker_for_the_page_and_take_the_focus_back() {
    let mut world = on(places().build(), CLAUDE);
    for name in ["Add skill", "More ways to add"] {
        assert!(world.rt.find_by_role("button", name).is_ok(), "{name}");
    }
    assert!(!world.shows("add-skill-empty"), "only on an empty page");
    let opened = |world: &World, name: &str| world.rt.find_by_role("dialog", name).is_ok();
    choose(&mut world, "add-from-library");
    assert!(opened(&world, "Add skill to Claude Code"));
    assert!(!world.shows("add-from-library"), "the menu closed");
    assert!(world.focus_within("picker-search"));
    world.press(Key::Escape);
    world.pass(0.5);
    assert!(world.focus_within(MENU));
    go(&mut world, DOCS);
    click(&mut world, "add-skill-empty");
    world.pass(0.5);
    assert!(opened(&world, "Add skill to docs-site"));
    world.press(Key::Escape);
    world.pass(0.5);
    assert!(world.focus_within("add-skill-empty"));
}

#[test]
fn add_skill_is_inert_while_a_change_blocks_or_the_folder_is_missing() {
    let gone = places().workspace("gone", &[]).missing().build();
    let mut world = on(gone, "nav-workspace-gone");
    for key in HALVES.into_iter().chain(["add-skill-empty"]) {
        let why = world.help_of(key);
        assert_eq!(why.as_deref(), Some("The workspace folder is missing."));
        assert!(world.has_state(key, "disabled"), "{key}");
        click(&mut world, key);
    }
    assert!(!world.shows(PICKER) && !world.shows("add-from-library"));
    let mut world = on(updating(), ATLAS);
    for key in HALVES {
        assert!(world.has_state(key, "disabled"), "{key}");
        click(&mut world, key);
    }
    assert!(!world.shows(PICKER) && !world.shows("add-from-library"));
}

#[test]
fn the_menu_offers_the_skills_found_on_the_page_even_ones_the_search_hides() {
    let mut world = on(ignoring(&["legacy-lint"]), ATLAS);
    search(&mut world, "release");
    click(&mut world, MENU);
    let named = |world: &World, name: &str| world.rt.find_by_role("menuitem", name).is_ok();
    assert!(named(&world, "Import 1 found…"), "legacy-lint is ignored");
    assert!(!world.has_state(IMPORT_FOUND, "disabled"));
    click(&mut world, IGNORE_FOUND);
    assert!(!world.shows(IGNORE_FOUND), "the menu closed");
    let both = ["component-patterns", "legacy-lint"];
    land(&mut world, ignoring(&both));
    assert_eq!(segments(&world), ["1", "1", "0", "0"], "both are ignored");
    click(&mut world, MENU);
    assert!(named(&world, "Import found…"), "none is left to offer");
    for key in [IMPORT_FOUND, IGNORE_FOUND] {
        assert!(world.has_state(key, "disabled"), "{key}");
        click(&mut world, key);
    }
    assert!(world.rt.state.gate.attempt.is_none());
    assert!(!world.shows("import-skills-dialog"));
}

#[test]
fn ignore_all_found_waits_for_sync() {
    let mut syncing = places().build();
    syncing.syncing = Some(SyncAction::Push);
    let mut world = on(syncing, ATLAS);
    click(&mut world, MENU);
    assert!(!world.has_state(IMPORT_FOUND, "disabled"), "it only looks");
    assert!(world.has_state(IGNORE_FOUND, "disabled"));
    click(&mut world, IGNORE_FOUND);
    assert!(world.rt.state.gate.attempt.is_none());
}
