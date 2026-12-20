//! Folders on a live engine: what the tabs show is what the library stores, after a relaunch
//! too.

use super::tab_key;
use crate::snapshot_query::fixture::Fixture;
use crate::state::State;
use crate::testing::World;
use rune::{Key, Runtime};
use skillbinder_proto::{Folder, FolderId};

/// The library's folders by name, in their order.
fn stored(rt: &Runtime<State>) -> Vec<String> {
    let library = rt.state.snapshot.library.as_ref();
    let mut folders: Vec<&Folder> =
        library.map_or(Vec::new(), |l| l.library.folders.iter().collect());
    folders.sort_by_key(|folder| folder.position);
    folders.iter().map(|folder| folder.name.clone()).collect()
}

fn id_of(world: &World, name: &str) -> FolderId {
    let library = world.rt.state.snapshot.library.as_ref();
    let folders = library.map_or(&[][..], |library| library.library.folders.as_slice());
    let folder = folders.iter().find(|folder| folder.name == name);
    folder.map_or_else(
        || panic!("no folder named {name}"),
        |folder| folder.id.clone(),
    )
}

/// The stored folders' tabs' keys, in the order they show.
fn tabs(world: &World) -> Vec<String> {
    let all = tab_key(None);
    let elements = world.rt.elements();
    let tab = |key: &String| {
        elements
            .iter()
            .any(|e| e.key.as_ref() == Some(key) && e.role == "tab")
    };
    let keys = world.keys("folder-").into_iter();
    keys.filter(|key| *key != all && key != "folder-creating" && tab(key))
        .collect()
}

/// Double-clicks the tab, after a click elsewhere so an earlier click does not count.
fn rename(world: &mut World, tab: &str) {
    world.rt.click(&tab_key(None));
    world.rt.click(tab);
    world.rt.click(tab);
    world.frame();
}

fn name_field(world: &mut World, name: &str) {
    let name = name.to_owned();
    world.rt.update(move |s, _| {
        if let Some(window) = &mut s.window {
            let field = &mut window.pages.library.folders.name;
            field.text.clone_from(&name);
            field.anchor = name.len();
            field.focus = name.len();
        }
    });
    world.frame();
}

/// Opens the tab's menu with a secondary click and picks Delete….
fn open_delete(world: &mut World, tab: &str) {
    let Some((x, y)) = world.rt.find(tab) else {
        panic!("{tab} shows");
    };
    world.rt.secondary_down(x, y);
    world.rt.secondary_up(x, y);
    world.frame();
    world.rt.click("folder-delete");
    world.frame();
}

fn create(world: &mut World, name: &str) {
    world.rt.click("folder-create");
    world.frame();
    assert!(
        world.focus_within("folder-name-field"),
        "the field takes focus"
    );
    name_field(world, name);
    world.press(Key::Enter);
    assert!(
        world.shows("folder-creating"),
        "the new folder shows while it saves"
    );
    let named = name.to_owned();
    world.until("the folder is stored", move |rt| {
        stored(rt).contains(&named)
    });
    world.until("the save lands", |rt| rt.state.gate.attempt.is_none());
    assert!(!world.shows("folder-creating"));
    assert!(
        world.focus_within("folder-create"),
        "focus goes back to Add folder"
    );
}

#[test]
fn add_rename_and_cancel_save_only_what_enter_confirms() {
    let mut world = World::live();
    create(&mut world, "Work");
    create(&mut world, "Docs");
    assert_eq!(stored(&world.rt), ["Work", "Docs"]);
    let work = tab_key(Some(&id_of(&world, "Work")));
    rename(&mut world, &work);
    assert!(
        world.shows("folder-name-field"),
        "a double-click renames in place"
    );
    name_field(&mut world, "Notes");
    world.press(Key::Escape);
    assert!(!world.shows("folder-name-field"), "Escape cancels");
    assert!(world.focus_within(&work), "focus goes back to the tab");
    assert_eq!(stored(&world.rt), ["Work", "Docs"]);
    rename(&mut world, &work);
    name_field(&mut world, "  ");
    world.press(Key::Enter);
    assert!(!world.shows("folder-name-field"), "a blank name cancels");
    assert!(world.focus_within(&work));
    assert_eq!(stored(&world.rt), ["Work", "Docs"]);
    rename(&mut world, &work);
    name_field(&mut world, "Notes");
    world.press(Key::Enter);
    world.until("the rename is stored", |rt| stored(rt) == ["Notes", "Docs"]);
    world.until("the save lands", |rt| rt.state.gate.attempt.is_none());
    assert!(world.focus_within(&work), "the renamed tab keeps focus");
}

#[test]
fn a_dragged_tab_saves_its_new_place_and_a_relaunch_keeps_it() {
    let mut world = World::live();
    create(&mut world, "Work");
    create(&mut world, "Docs");
    let work = tab_key(Some(&id_of(&world, "Work")));
    let docs = tab_key(Some(&id_of(&world, "Docs")));
    world.frame();
    let (Some((x, y)), Some((past, _))) = (world.rt.find(&work), world.rt.find(&docs)) else {
        panic!("the tabs are not on screen");
    };
    world.rt.pointer_down(x, y);
    world.frame();
    let step = (past - x) / 2.0;
    world.rt.pointer_move(x + step, y);
    world.frame();
    world.rt.pointer_move(past + step, y);
    world.frame();
    assert_eq!(
        tabs(&world),
        [docs.clone(), work.clone()],
        "the order follows the drag"
    );
    world.rt.pointer_up(past + step, y);
    world.frame();
    assert_eq!(
        tabs(&world),
        [docs.clone(), work.clone()],
        "the order shows while it saves"
    );
    world.until("the order is stored", |rt| stored(rt) == ["Docs", "Work"]);
    let mut world = world.relaunch();
    world.until("the library loads", |rt| {
        rt.state.snapshot.library.is_some()
    });
    world.frame();
    assert_eq!(stored(&world.rt), ["Docs", "Work"]);
    assert_eq!(tabs(&world), [docs, work]);
}

#[test]
fn a_drag_while_a_tab_is_renamed_saves_nothing() {
    let mut world = World::live();
    for name in ["Work", "Docs", "Misc"] {
        create(&mut world, name);
    }
    let work = tab_key(Some(&id_of(&world, "Work")));
    let docs = tab_key(Some(&id_of(&world, "Docs")));
    let misc = tab_key(Some(&id_of(&world, "Misc")));
    rename(&mut world, &work);
    assert!(world.shows("folder-name-field"));
    let (Some((x, y)), Some((past, _))) = (world.rt.find(&docs), world.rt.find(&misc)) else {
        panic!("the tabs are not on screen");
    };
    world.rt.pointer_down(x, y);
    world.frame();
    world.rt.pointer_move(past + (past - x), y);
    world.frame();
    world.rt.pointer_up(past + (past - x), y);
    world.frame();
    assert!(
        world.rt.state.gate.attempt.is_none(),
        "an order short of the renamed folder is never saved"
    );
    assert_eq!(stored(&world.rt), ["Work", "Docs", "Misc"]);
}

#[test]
fn a_tabs_menu_deletes_its_folder_after_asking() {
    let mut world = World::live();
    create(&mut world, "Work");
    let work = tab_key(Some(&id_of(&world, "Work")));
    open_delete(&mut world, &work);
    assert!(world.shows_text("Delete Work? Its 0 skills stay in the library."));
    world.rt.click("folder-delete-confirm");
    world.frame();
    world.until("the folder is gone", |rt| stored(rt).is_empty());
    let mut world = world.relaunch();
    world.until("the library loads", |rt| {
        rt.state.snapshot.library.is_some()
    });
    assert!(stored(&world.rt).is_empty());
    world.frame();
    assert!(tabs(&world).iter().all(|key| key == "folder-all"));
}

#[test]
fn deleting_a_folder_counts_the_skills_filed_in_it() {
    let library = Fixture::new()
        .folder("work", "Work")
        .folder("docs", "Docs")
        .skill("pdf", "Read PDFs.", Some("work"))
        .skill("sql", "Write SQL.", Some("work"))
        .skill("zip", "Zip files.", Some("docs"))
        .build();
    let mut world = World::showing(library);
    open_delete(&mut world, &tab_key(Some(&FolderId("work".to_owned()))));
    assert!(world.shows_text("Delete Work? Its 2 skills stay in the library."));
}

#[test]
fn many_tabs_scroll_sideways_inside_the_header_and_add_folder_stays_reachable() {
    let mut fixture = Fixture::new();
    for n in 0..12 {
        fixture = fixture.folder(&format!("p{n}"), &format!("Project {n}"));
    }
    let mut world = World::showing(fixture.build());
    let rect = |world: &World, key: &str| {
        let elements = world.rt.elements();
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.map_or_else(|| panic!("{key} is not on screen"), |e| e.rect)
    };
    let strip = rect(&world, "folder-strip");
    let header = rect(&world, "header");
    assert!(
        strip[0] + strip[2] <= header[0] + header[2],
        "the strip ends inside the header"
    );
    assert!(
        rect(&world, "folder-create")[0] >= strip[0] + strip[2],
        "Add folder starts out of view"
    );
    let (x, y) = (strip[0] + strip[2] / 2.0, strip[1] + strip[3] / 2.0);
    for _ in 0..20 {
        world.rt.wheel_xy(x, y, -200.0, 0.0);
        world.frame();
    }
    world.pass(1.0);
    let add = rect(&world, "folder-create");
    assert!(
        add[0] + add[2] <= strip[0] + strip[2] + 0.5,
        "the wheel brings Add folder into view"
    );
    world.rt.click("folder-create");
    world.pass(1.0);
    let field = rect(&world, "folder-name-field");
    assert!(
        field[0] + field[2] <= strip[0] + strip[2] + 0.5,
        "the name field opens in view"
    );
    world.press(Key::Escape);
    world.pass(1.0);
    let add = rect(&world, "folder-create");
    assert!(
        add[0] + add[2] <= strip[0] + strip[2] + 0.5,
        "Add folder, focused again, is in view"
    );
}

#[test]
fn tab_brings_a_tab_out_of_view_into_the_strip() {
    let mut fixture = Fixture::new();
    for n in 0..12 {
        fixture = fixture.folder(&format!("p{n}"), &format!("Project {n}"));
    }
    let mut world = World::showing(fixture.build());
    world.rt.click(&tab_key(None));
    world.frame();
    for _ in 0..40 {
        if world.focus_within("folder-create") {
            break;
        }
        world.press(Key::Tab);
    }
    assert!(
        world.focus_within("folder-create"),
        "Tab reaches Add folder"
    );
    world.pass(1.0);
    let elements = world.rt.elements();
    let rect = |key: &str| {
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.map_or_else(|| panic!("{key} is not on screen"), |e| e.rect)
    };
    let (strip, add) = (rect("folder-strip"), rect("folder-create"));
    assert!(
        add[0] + add[2] <= strip[0] + strip[2] + 0.5,
        "focus scrolls Add folder into view"
    );
}
