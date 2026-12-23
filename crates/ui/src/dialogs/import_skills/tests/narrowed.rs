//! The dialog a place's page opened: a found row's lists only that row's skill, and the Add
//! menu's every skill the page offers (U6).

use super::{DIALOG, check, found, land, name_of, version, world};
use crate::activity::Activity;
use crate::state::Change;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::FoundImport;

const IMPORT: &str = "found-import-review";

/// The workspace `web`'s page, where `found`'s skills were found, `ignored` ignored.
fn page(found: &FoundImport, ignored: &[&str]) -> World {
    let mut world = world(found, ignored);
    world.rt.click("nav-workspace-web");
    world.frame();
    world
}

#[test]
fn a_found_rows_import_lists_ticks_and_imports_only_its_skill() {
    let all = found(vec![version("lint", false), version("review", false)]);
    let mut world = page(&all, &[]);
    assert_eq!(name_of(&world, IMPORT).as_deref(), Some("Import review"));
    world.rt.click(IMPORT);
    world.frame();
    assert!(world.shows("import-scanning"), "it scans afresh");
    land(&mut world, Ok(all));
    assert!(!world.shows("import-check-lint"), "only the row's skill");
    assert_eq!(check(&world, "import-check-review"), "ticked");
    world.rt.click("import-apply");
    world.frame();
    let importing = Activity::Importing { skills: 1 };
    assert_eq!(world.rt.state.gate.change, Some(Change::Running(importing)));
}

#[test]
fn its_skill_imported_elsewhere_meanwhile_leaves_nothing_to_import() {
    let mut world = page(&found(vec![version("review", false)]), &[]);
    world.rt.click(IMPORT);
    world.frame();
    land(&mut world, Ok(found(vec![version("lint", false)])));
    assert!(world.shows("import-empty"));
    world.press(Key::Escape);
    world.pass(0.5);
    assert!(!world.shows(DIALOG));
    assert!(world.focus_within(IMPORT), "the focus returns to the row");
}

#[test]
fn a_found_rows_import_waits_for_a_blocking_change() {
    let shown = found(vec![version("review", false)]);
    let mut world = page(&shown, &[]);
    assert!(!world.has_state(IMPORT, "disabled"));
    let mut updating = world.rt.state.snapshot.as_ref().clone();
    updating.updating = Some((0, 2));
    world.publish(updating);
    assert!(world.has_state(IMPORT, "disabled"));
    world.rt.click(IMPORT);
    world.frame();
    assert!(!world.shows(DIALOG));
}

#[test]
fn the_add_menus_import_lists_every_skill_the_page_offers() {
    let here = |slug| version(slug, false);
    let elsewhere = version("notes", true);
    let all = found(vec![here("lint"), here("old"), here("review"), elsewhere]);
    let mut world = page(&all, &["old"]);
    world.rt.click("add-skill-menu");
    world.frame();
    world.rt.click("add-import-found");
    world.frame();
    land(&mut world, Ok(all));
    for (slug, listed) in [
        ("lint", true),
        ("review", true),
        ("old", false),
        ("notes", false),
    ] {
        assert_eq!(
            world.shows(&format!("import-check-{slug}")),
            listed,
            "{slug}"
        );
    }
    world.press(Key::Escape);
    world.pass(0.5);
    assert!(world.focus_within("add-skill-menu"));
}
