//! Preset rows: activating, adding, renaming, and dragging.

use super::{
    active, create_preset, default_id, drag, preset_field, preset_names, rename, row_key,
    row_shows, settled, type_into,
};
use crate::activity::Activity;
use crate::presets::active_fill;
use crate::state::Change;
use crate::testing::World;
use rune::{Cursor, Key};
use skillbinder_design::kit::kit;

fn fill_of(world: &World, key: &str) -> Option<rune::Color> {
    let elements = world.rt.elements();
    let keyed = elements.iter().find(|e| e.key.as_deref() == Some(key));
    keyed.map(|element| element.fill)
}

#[test]
fn a_clicked_preset_activates_through_the_strip_and_shows_active() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    let default = default_id();
    assert!(world.shows(&format!("preset-active-{default}")));
    assert!(!world.shows(&format!("preset-active-{work}")));
    world.rt.click(&row_key(&work));
    world.frame();
    let switching = Some(Change::Running(Activity::Switching {
        preset: "Work".into(),
    }));
    assert_eq!(world.rt.state.gate.change, switching, "the switch blocks");
    assert!(world.shows("activation-strip-layer"), "the strip runs it");
    assert!(
        world.shows(&format!("preset-active-{work}")),
        "Work shows active at once"
    );
    assert!(!world.shows(&format!("preset-active-{default}")));
    world.until("Work is active", |rt| active(rt) == Some(work.clone()));
    settled(&mut world);
    world.pass(1.0);
    assert!(
        world.shows(&format!("preset-active-{work}")),
        "the check moves"
    );
    assert!(!world.shows(&format!("preset-active-{default}")));
    assert_eq!(
        fill_of(&world, &row_key(&work)),
        Some(active_fill(None, &kit(false))),
        "the active row shows a faint fill",
    );
}

#[test]
fn add_names_a_preset_after_default_and_a_refused_name_removes_its_row() {
    let mut world = World::live();
    create_preset(&mut world, "Work");
    assert_eq!(preset_names(&world.rt), ["Default", "Work"]);
    assert!(world.focus_within("preset-create"), "focus goes back to +");
    world.rt.click("preset-create");
    world.frame();
    // The engine compares names without case.
    type_into(&mut world, preset_field, "WORK");
    world.press(Key::Enter);
    assert!(
        world.shows("preset-creating"),
        "the new preset shows while it saves"
    );
    settled(&mut world);
    assert!(
        !world.shows("preset-creating"),
        "a refused create removes the row"
    );
    assert!(world.shows("global-error"));
    assert!(world.shows_text("Preset names must be unique."));
    assert_eq!(preset_names(&world.rt), ["Default", "Work"]);
}

#[test]
fn renaming_a_preset_to_its_own_name_saves_nothing() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    rename(&mut world, &row_key(&work), "preset-rename");
    type_into(&mut world, preset_field, " Work ");
    world.press(Key::Enter);
    assert!(!world.shows("preset-name-field"), "the field closes");
    assert!(world.rt.state.gate.attempt.is_none(), "nothing saves");
    assert!(world.shows(&row_key(&work)));
}

#[test]
fn rename_in_the_menu_names_a_preset_in_place() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    rename(&mut world, &row_key(&work), "preset-rename");
    assert!(
        world.focus_within("preset-name-field"),
        "the name field takes the row's place"
    );
    assert!(!world.shows(&row_key(&work)));
    type_into(&mut world, preset_field, "Docs");
    world.press(Key::Escape);
    assert!(!world.shows("preset-name-field"), "Escape cancels");
    assert_eq!(preset_names(&world.rt), ["Default", "Work"]);
    rename(&mut world, &row_key(&work), "preset-rename");
    type_into(&mut world, preset_field, "Docs");
    world.press(Key::Enter);
    assert!(
        world.shows_text("Docs"),
        "the new name shows while it saves"
    );
    assert_eq!(preset_names(&world.rt), ["Default", "Work"]);
    world.until("the rename is stored", |rt| {
        preset_names(rt) == ["Default", "Docs"]
    });
    settled(&mut world);
    assert!(
        world.focus_within(&row_key(&work)),
        "focus goes back to the row"
    );
}

#[test]
fn a_refused_rename_shows_the_stored_name_and_why() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    rename(&mut world, &row_key(&work), "preset-rename");
    type_into(&mut world, preset_field, "default");
    world.press(Key::Enter);
    assert!(row_shows(&world, &row_key(&work), "default"));
    settled(&mut world);
    assert!(
        row_shows(&world, &row_key(&work), "Work"),
        "the stored name shows again"
    );
    assert!(world.shows_text("Preset names must be unique."));
}

#[test]
fn a_dragged_preset_shows_a_closed_hand_until_it_is_released() {
    let mut world = World::live();
    let work = row_key(&create_preset(&mut world, "Work"));
    assert_eq!(world.cursor_over(&work), Cursor::Pointer);
    let Some((x, y)) = world.rt.find(&work) else {
        panic!("the row is not on screen");
    };
    world.rt.pointer_down(x, y);
    world.frame();
    world.rt.pointer_move(x, y + 20.0);
    world.frame();
    assert_eq!(world.rt.cursor(), Cursor::Grabbing);
    world.rt.pointer_up(x, y + 20.0);
    world.frame();
    assert_eq!(world.cursor_over(&work), Cursor::Pointer);
}

#[test]
fn a_dragged_preset_saves_its_place_and_default_stays_first() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    let docs = create_preset(&mut world, "Docs");
    drag(&mut world, &row_key(&docs), &row_key(&work));
    world.until("the order is stored", |rt| {
        preset_names(rt) == ["Default", "Docs", "Work"]
    });
    settled(&mut world);
    let default = row_key(&default_id());
    drag(&mut world, &row_key(&work), &default);
    world.until("the order is stored", |rt| {
        preset_names(rt) == ["Default", "Work", "Docs"]
    });
    settled(&mut world);
    drag(&mut world, &default, &row_key(&docs));
    assert!(
        world.rt.state.gate.attempt.is_none(),
        "Default does not move"
    );
    assert_eq!(preset_names(&world.rt), ["Default", "Work", "Docs"]);
}
