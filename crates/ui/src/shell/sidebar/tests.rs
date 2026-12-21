//! The sidebar on a live engine: what its rows show is what the library and the workspaces store.

mod agents;
mod chrome;
mod preset_menu;
mod presets;
mod workspaces;

use crate::state::State;
use crate::testing::World;
use rune::{Key, Runtime, TextEdit};
use skillbinder_proto::{Preset, PresetId, Workspace, WorkspaceId};

/// The library's presets, in their order.
fn presets(rt: &Runtime<State>) -> Vec<Preset> {
    let library = rt.state.snapshot.library.as_ref();
    let mut presets: Vec<Preset> = library.map_or(Vec::new(), |l| l.library.presets.clone());
    presets.sort_by_key(|preset| preset.position);
    presets
}

fn preset_names(rt: &Runtime<State>) -> Vec<String> {
    presets(rt).into_iter().map(|preset| preset.name).collect()
}

fn preset(world: &World, name: &str) -> Preset {
    let found = presets(&world.rt)
        .into_iter()
        .find(|preset| preset.name == name);
    found.unwrap_or_else(|| panic!("no preset named {name}"))
}

fn active(rt: &Runtime<State>) -> Option<PresetId> {
    let library = rt.state.snapshot.library.as_ref()?;
    Some(library.library.active_preset.clone())
}

fn default_id() -> PresetId {
    PresetId(Preset::DEFAULT_ID.to_owned())
}

/// Waits until no save or change runs.
fn settled(world: &mut World) {
    world.until("the save lands", |rt| {
        rt.state.gate.attempt.is_none() && rt.state.gate.change.is_none()
    });
    world.frame();
}

/// The workspaces, in their order.
fn workspaces(rt: &Runtime<State>) -> Vec<Workspace> {
    let mut workspaces = rt.state.snapshot.workspaces.clone();
    workspaces.sort_by_key(|workspace| workspace.position);
    workspaces
}

fn row_key(id: &PresetId) -> String {
    super::presets::key(id)
}

fn workspace_key(id: &WorkspaceId) -> String {
    super::workspaces::key(id)
}

/// Writes `name` into the field `edit` finds, its caret at the end.
fn type_into(world: &mut World, edit: fn(&mut State) -> Option<&mut TextEdit>, name: &str) {
    let name = name.to_owned();
    world.rt.update(move |s, _| {
        if let Some(field) = edit(s) {
            field.text.clone_from(&name);
            field.anchor = name.len();
            field.focus = name.len();
        }
    });
    world.frame();
}

fn preset_field(s: &mut State) -> Option<&mut TextEdit> {
    super::presets::rows(s).map(|rows| &mut rows.name)
}

fn workspace_field(s: &mut State) -> Option<&mut TextEdit> {
    super::workspaces::rows(s).map(|rows| &mut rows.name)
}

/// Adds a preset with "+" and waits until the library holds it.
fn create_preset(world: &mut World, name: &str) -> PresetId {
    world.rt.click("preset-create");
    world.frame();
    assert!(
        world.focus_within(super::presets::FIELD),
        "the field takes focus"
    );
    type_into(world, preset_field, name);
    world.press(Key::Enter);
    let named = name.to_owned();
    world.until("the preset is stored", move |rt| {
        preset_names(rt).contains(&named)
    });
    world.until("the save lands", |rt| rt.state.gate.attempt.is_none());
    preset(world, name).id
}

/// Adds the empty folder `folder` as a workspace through the engine, and waits for its row.
fn add_workspace(world: &mut World, folder: &std::path::Path) -> WorkspaceId {
    let client = world.rt.state.svc.client.clone();
    let path = folder.to_path_buf();
    let added = world.block_on(async move {
        let grant = client.grant_directory(path).await?;
        client.add_workspaces(grant.id).await
    });
    let added = added.unwrap_or_else(|error| panic!("the workspace: {}", error.message));
    let id = added.first().map(|w| w.id.clone());
    let id = id.unwrap_or_else(|| panic!("the folder adds a workspace"));
    let shown = id.clone();
    world.until("the workspace shows", move |rt| {
        rt.state.snapshot.workspaces.iter().any(|w| w.id == shown)
    });
    world.frame();
    id
}

/// Whether the row keyed `row` shows `text`.
fn row_shows(world: &World, row: &str, text: &str) -> bool {
    let inside = format!("/{row}/");
    let elements = world.rt.elements();
    elements.iter().any(|element| {
        !element.exiting && element.path.contains(&inside) && element.text.as_deref() == Some(text)
    })
}

/// Opens the menu of the row keyed `key` with a secondary click.
fn open_menu(world: &mut World, key: &str) {
    let Some((x, y)) = world.rt.find(key) else {
        panic!("{key} shows");
    };
    world.rt.secondary_down(x, y);
    world.rt.secondary_up(x, y);
    world.frame();
}

/// Picks Rename in the menu of the row keyed `row`, whose item is keyed `item`.
fn rename(world: &mut World, row: &str, item: &str) {
    open_menu(world, row);
    world.rt.click(item);
    world.frame();
}

/// Drags the row keyed `from` past the middle of the row keyed `past`, once the rows are at rest:
/// a row an earlier drag released slides back to its place over a few frames, and a press
/// meant for the row it passes would land on it.
fn drag(world: &mut World, from: &str, past: &str) {
    world.pass(1.0);
    let (Some((x, y)), Some((_, to))) = (world.rt.find(from), world.rt.find(past)) else {
        panic!("the rows are not on screen");
    };
    world.rt.pointer_down(x, y);
    world.frame();
    let step = (to - y) / 2.0;
    world.rt.pointer_move(x, y + step);
    world.frame();
    world.rt.pointer_move(x, to + step);
    world.frame();
    world.rt.pointer_up(x, to + step);
    world.frame();
}
