//! The dialog a page's found row opened, which lists only that row's skill (U6).

use super::{DIALOG, check, found, land, name_of, version, world};
use crate::activity::Activity;
use crate::state::Change;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::FoundImport;

const IMPORT: &str = "found-import-review";

/// The workspace `web`'s page, where `found`'s skills were found.
fn page(found: &FoundImport) -> World {
    let mut world = world(found, &[]);
    world.rt.click("nav-workspace-web");
    world.frame();
    world
}

#[test]
fn a_found_rows_import_lists_ticks_and_imports_only_its_skill() {
    let all = found(vec![version("lint", false), version("review", false)]);
    let mut world = page(&all);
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
    let mut world = page(&found(vec![version("review", false)]));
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
    let mut world = page(&shown);
    assert!(!world.has_state(IMPORT, "disabled"));
    let mut updating = world.rt.state.snapshot.as_ref().clone();
    updating.updating = Some((0, 2));
    world.publish(updating);
    assert!(world.has_state(IMPORT, "disabled"));
    world.rt.click(IMPORT);
    world.frame();
    assert!(!world.shows(DIALOG));
}
