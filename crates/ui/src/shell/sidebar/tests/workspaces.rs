//! Workspace rows: adding one through the folder picker, its menu, renaming, and dragging.

use super::{
    add_workspace, drag, open_menu, rename, row_shows, settled, type_into, workspace_field,
    workspace_key, workspaces,
};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use rune::{FileDialogKind, Key};
use skillbinder_proto::{ErrorCategory, PresetColor, PresetIcon, WorkspaceId};
use std::path::PathBuf;

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|error| panic!("a folder: {error}"))
}

fn pick(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

fn label_of(world: &World, key: &str) -> Option<String> {
    let elements = world.rt.elements();
    let keyed = elements.iter().find(|e| e.key.as_deref() == Some(key));
    keyed.and_then(|element| element.label.clone())
}

#[test]
fn add_picks_a_folder_in_the_folder_picker_and_its_row_shows_its_count() {
    let mut world = World::live();
    let picked = folder();
    pick(&mut world, "workspace-add");
    let Some((kind, options)) = world.rt.file_dialog() else {
        panic!("the folder picker opens");
    };
    assert_eq!(kind, FileDialogKind::Folder);
    assert_eq!(options.title, "Add workspace");
    let answered = world
        .rt
        .resolve_file_dialog(Some(picked.path().to_path_buf()));
    assert!(answered.is_ok());
    world.until("the workspace shows", |rt| {
        rt.state.snapshot.workspaces.len() == 1
    });
    settled(&mut world);
    let id = workspaces(&world.rt)[0].id.clone();
    let row = workspace_key(&id);
    assert!(world.shows(&row));
    assert!(row_shows(&world, &row, "0"), "the row shows its count");
}

#[test]
fn a_folder_picked_after_other_work_started_shows_why_it_was_not_added() {
    let mut world = World::live();
    let picked = folder();
    pick(&mut world, "workspace-add");
    world
        .rt
        .update(|s, _| s.gate.attempt = Some(s.attempts.next()));
    let answered = world
        .rt
        .resolve_file_dialog(Some(picked.path().to_path_buf()));
    assert!(answered.is_ok());
    world.frame();
    let error = world.rt.state.window.as_ref().and_then(|w| w.error.clone());
    let Some(error) = error else {
        panic!("the error notice says why the folder was not added");
    };
    assert_eq!(error.category, ErrorCategory::Busy);
    assert!(world.rt.state.snapshot.workspaces.is_empty());
}

#[test]
fn add_waits_while_anything_blocks() {
    let mut world = World::live();
    world
        .rt
        .update(|s, _| s.gate.attempt = Some(s.attempts.next()));
    world.frame();
    assert!(world.disabled("workspace-add"));
    pick(&mut world, "workspace-add");
    assert!(world.rt.file_dialog().is_none(), "no folder picker opens");
}

#[test]
fn a_cancelled_folder_picker_adds_nothing() {
    let mut world = World::live();
    pick(&mut world, "workspace-add");
    assert!(world.rt.resolve_file_dialog(None).is_ok());
    world.frame();
    assert!(world.rt.state.gate.attempt.is_none());
    assert!(world.rt.state.snapshot.workspaces.is_empty());
}

#[test]
fn a_workspace_whose_folder_is_gone_shows_the_warning_mark() {
    let snapshot = Fixture::new().workspace("api", &[]).missing().build();
    let world = World::showing(snapshot);
    let id = WorkspaceId("api".into());
    assert!(world.shows("workspace-missing-api"));
    let elements = world.rt.elements();
    let count = elements.iter().find(|element| {
        element.path.contains("nav-workspace-api/") && element.key.as_deref() == Some("detail")
    });
    assert!(count.is_none(), "the mark replaces the count");
    assert_eq!(
        label_of(&world, &workspace_key(&id)).as_deref(),
        Some("api, folder missing"),
    );
}

#[test]
fn a_color_and_an_icon_picked_in_the_menu_are_saved_and_folder_puts_the_glyph_back() {
    let mut world = World::live();
    let picked = folder();
    let id = add_workspace(&mut world, picked.path());
    let row = workspace_key(&id);
    open_menu(&mut world, &row);
    pick(&mut world, "menu-color");
    pick(&mut world, "color-blue");
    world.until("the color is stored", |rt| {
        workspaces(rt)[0].color == Some(PresetColor::Blue)
    });
    settled(&mut world);
    open_menu(&mut world, &row);
    pick(&mut world, "menu-icon");
    pick(&mut world, "icon-rocket");
    world.until("the icon is stored", |rt| {
        workspaces(rt)[0].icon == Some(PresetIcon::Rocket)
    });
    settled(&mut world);
    open_menu(&mut world, &row);
    pick(&mut world, "menu-icon");
    pick(&mut world, "icon-folder");
    world.until("the glyph is back", |rt| workspaces(rt)[0].icon.is_none());
}

#[test]
fn an_image_chosen_in_the_menu_is_saved_and_remove_image_drops_it() {
    let mut world = World::live();
    let picked = folder();
    let id = add_workspace(&mut world, picked.path());
    let row = workspace_key(&id);
    open_menu(&mut world, &row);
    pick(&mut world, "menu-icon");
    assert!(world.shows_text("Choose Image…"));
    pick(&mut world, "workspace-image-choose");
    let Some((_, options)) = world.rt.file_dialog() else {
        panic!("the file picker opens");
    };
    assert_eq!(options.title, "Choose workspace icon");
    let image: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "assets", "icon.png"]
        .iter()
        .collect();
    assert!(world.rt.resolve_file_dialog(Some(image)).is_ok());
    world.until("the image is stored", |rt| {
        workspaces(rt)[0].image.is_some()
    });
    settled(&mut world);
    open_menu(&mut world, &row);
    assert!(world.shows("workspace-image-remove"));
    pick(&mut world, "workspace-image-remove");
    world.until("the image is gone", |rt| workspaces(rt)[0].image.is_none());
}

#[test]
fn rename_in_the_menu_names_a_workspace_in_place() {
    let mut world = World::live();
    let picked = folder();
    let id = add_workspace(&mut world, picked.path());
    rename(&mut world, &workspace_key(&id), "workspace-rename");
    assert!(world.focus_within("workspace-name-field"));
    type_into(&mut world, workspace_field, "Site");
    world.press(Key::Enter);
    assert!(
        row_shows(&world, &workspace_key(&id), "Site"),
        "the new name shows while it saves"
    );
    world.until("the name is stored", |rt| workspaces(rt)[0].name == "Site");
    settled(&mut world);
    assert!(world.focus_within(&workspace_key(&id)));
}

#[test]
fn a_dragged_workspace_and_move_up_save_their_place() {
    let mut world = World::live();
    let (first, second) = (folder(), folder());
    let a = add_workspace(&mut world, first.path());
    let b = add_workspace(&mut world, second.path());
    let order = |world: &World| -> Vec<WorkspaceId> {
        workspaces(&world.rt).into_iter().map(|w| w.id).collect()
    };
    assert_eq!(order(&world), [a.clone(), b.clone()]);
    drag(&mut world, &workspace_key(&b), &workspace_key(&a));
    world.until("the order is stored", |rt| {
        workspaces(rt).first().map(|w| &w.id) == Some(&b)
    });
    settled(&mut world);
    open_menu(&mut world, &workspace_key(&a));
    assert!(world.disabled("workspace-move-down"), "a is last");
    pick(&mut world, "workspace-move-up");
    world.until("the order is stored", |rt| {
        workspaces(rt).first().map(|w| &w.id) == Some(&a)
    });
}

#[test]
fn remove_asks_and_forgets_the_workspace() {
    let mut world = World::live();
    let picked = folder();
    let id = add_workspace(&mut world, picked.path());
    open_menu(&mut world, &workspace_key(&id));
    pick(&mut world, "workspace-remove");
    assert!(world.shows("workspace-remove-confirm"));
    assert!(world.shows_text(
        "Removes the workspace from SkillBinder. Files in the folder are not touched."
    ));
    pick(&mut world, "workspace-remove-confirm");
    world.until("the workspace is gone", |rt| {
        rt.state.snapshot.workspaces.is_empty()
    });
    settled(&mut world);
    world.pass(1.0);
    assert!(!world.shows("workspace-remove-confirm"));
}
