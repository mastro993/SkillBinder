//! A preset's menu: Clone, Color, Icon, Move Up and Down, and Delete….

use super::{active, create_preset, default_id, open_menu, preset_names, row_key, settled};
use crate::activity::{Activity, Landing};
use crate::presets::preset_ink;
use crate::shell::sidebar::preset_menu::copy_name;
use crate::state::Change;
use crate::strip::block;
use crate::testing::World;
use rune_kit::Hsv;
use skillbinder_design::kit::kit;
use skillbinder_proto::{PresetColor, PresetIcon, Rgb};

fn pick(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

fn top(world: &World, key: &str) -> f32 {
    let elements = world.rt.elements();
    let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
    found.map_or_else(|| panic!("{key} shows"), |element| element.rect[1])
}

#[test]
fn defaults_menu_holds_only_clone_which_adds_a_copy_after_it() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    let default = row_key(&default_id());
    open_menu(&mut world, &default);
    assert!(world.shows("preset-clone"));
    for other in ["preset-rename", "menu-color", "menu-icon", "preset-delete"] {
        assert!(!world.shows(other), "Default's menu has no {other}");
    }
    pick(&mut world, "preset-clone");
    assert!(!world.shows("preset-clone"), "the menu closes");
    world.pass(0.5);
    let copy = top(&world, "preset-creating");
    assert!(
        top(&world, &default) < copy,
        "the copy shows after its source"
    );
    assert!(copy < top(&world, &row_key(&work)));
    assert!(world.shows_text("Copy of Default"));
    world.until("the copy is stored", |rt| {
        preset_names(rt) == ["Default", "Copy of Default", "Work"]
    });
    settled(&mut world);
    assert!(!world.shows("preset-creating"));
}

#[test]
fn a_color_and_an_icon_picked_in_the_menu_are_saved() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "menu-color");
    pick(&mut world, "color-red");
    assert!(!world.shows("color-red"), "the menu closes");
    world.until("the color is stored", |rt| {
        super::presets(rt)
            .iter()
            .any(|p| p.color == Some(PresetColor::Red))
    });
    settled(&mut world);
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "menu-icon");
    assert!(world.shows("icon-grid"));
    pick(&mut world, "icon-star");
    world.until("the icon is stored", |rt| {
        super::presets(rt)
            .iter()
            .any(|p| p.icon == PresetIcon::Star)
    });
    settled(&mut world);
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "menu-icon");
    assert!(
        world.has_state("icon-star", "checked"),
        "the icon is marked"
    );
}

#[test]
fn a_custom_color_is_saved_each_time_the_picker_commits_one() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "menu-color");
    pick(&mut world, "color-custom");
    assert!(world.shows("custom-color"), "the picker shows beside Color");
    pick(&mut world, "swatch0");
    world.until("the custom color is stored", |rt| {
        let presets = super::presets(rt);
        presets
            .iter()
            .any(|p| matches!(p.color, Some(PresetColor::Custom(_))))
    });
    settled(&mut world);
    assert!(world.shows("custom-color"), "the menu stays open");
}

#[test]
fn a_custom_color_committed_while_one_saves_is_saved_after_it() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "menu-color");
    pick(&mut world, "color-custom");
    // Two commits before the first save lands: the second waits, then saves.
    world.rt.click("swatch0");
    world.rt.click("swatch2");
    world.frame();
    let [red, green, blue] =
        Hsv::from_color(preset_ink(Some(PresetColor::ALL[2]), &kit(false))).to_srgb8();
    let last = Some(PresetColor::Custom(Rgb::from_rgb(red, green, blue)));
    world.until("the last committed color is stored", |rt| {
        super::presets(rt).iter().any(|p| p.color == last)
    });
    settled(&mut world);
    assert!(
        super::presets(&world.rt).iter().any(|p| p.color == last),
        "nothing older lands after it"
    );
}

#[test]
fn looks_are_disabled_while_other_work_runs() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "menu-color");
    world
        .rt
        .update(|s, _| s.gate.attempt = Some(s.attempts.next()));
    world.frame();
    assert!(world.disabled("color-red"));
    pick(&mut world, "color-red");
    assert!(world.shows("color-red"), "the menu stays open");
    pick(&mut world, "color-custom");
    let picked = world.rt.state.sidebar.custom.picked;
    world.rt.click("swatch0");
    world.frame();
    assert_eq!(world.rt.state.sidebar.custom.picked, picked);
    pick(&mut world, "menu-icon");
    assert!(world.disabled("icon-rocket"));
    pick(&mut world, "icon-rocket");
    assert!(world.shows("icon-rocket"), "the menu stays open");
}

#[test]
fn a_strip_that_starts_while_a_menu_is_open_blocks_the_menu() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    open_menu(&mut world, &row_key(&work));
    let activity = Activity::Switching {
        preset: "Review".into(),
    };
    let work = std::future::pending::<skillbinder_proto::AppResult<Landing>>();
    world
        .rt
        .update(move |s, _| block(s, activity, work, |_, _| {}));
    world.frame();
    world.rt.click("menu-color");
    world.frame();
    assert!(!world.shows("color-red"), "the strip takes the click");
    assert!(world.focus_within("activation-strip-layer"));
}

#[test]
fn move_up_and_down_step_a_preset_and_stop_at_the_ends() {
    let mut world = World::live();
    create_preset(&mut world, "Work");
    let docs = create_preset(&mut world, "Docs");
    open_menu(&mut world, &row_key(&docs));
    assert!(world.disabled("preset-move-down"), "Docs is last");
    pick(&mut world, "preset-move-up");
    world.until("the order is stored", |rt| {
        preset_names(rt) == ["Default", "Docs", "Work"]
    });
    settled(&mut world);
    open_menu(&mut world, &row_key(&docs));
    assert!(
        world.disabled("preset-move-up"),
        "Docs is first after Default"
    );
    pick(&mut world, "preset-move-down");
    world.until("the order is stored", |rt| {
        preset_names(rt) == ["Default", "Work", "Docs"]
    });
}

#[test]
fn deleting_another_preset_asks_and_runs_in_the_dialog() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "preset-delete");
    world.until("the dialog asks", |rt| {
        rt.find("preset-delete-confirm").is_some()
    });
    world.frame();
    assert!(world.shows_text("Delete Work? Its 0 skills stay in the library."));
    assert!(!world.shows("preset-delete-switch"), "nothing switches");
    pick(&mut world, "preset-delete-confirm");
    world.until("the preset is gone", |rt| preset_names(rt) == ["Default"]);
    settled(&mut world);
    world.pass(1.0);
    assert!(!world.shows("preset-delete-confirm"), "the dialog closes");
}

#[test]
fn deleting_the_active_preset_switches_to_default_under_the_strip() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    world.rt.click(&row_key(&work));
    world.until("Work is active", |rt| active(rt) == Some(work.clone()));
    settled(&mut world);
    world.pass(2.0);
    settled(&mut world);
    open_menu(&mut world, &row_key(&work));
    pick(&mut world, "preset-delete");
    world.until("the dialog asks", |rt| {
        rt.find("preset-delete-confirm").is_some()
    });
    world.frame();
    assert!(
        world.shows("preset-delete-switch"),
        "the dialog says what switches"
    );
    pick(&mut world, "preset-delete-confirm");
    let deleting = Some(Change::Running(Activity::DeletingActive {
        preset: "Work".into(),
    }));
    assert_eq!(world.rt.state.gate.change, deleting);
    assert!(world.shows("activation-strip-layer"));
    world.until("the preset is gone", |rt| preset_names(rt) == ["Default"]);
    assert_eq!(active(&world.rt), Some(default_id()));
}

#[test]
fn a_clone_is_named_as_the_engine_names_it() {
    let names = ["Default", "Work", "Copy of work"];
    assert_eq!(copy_name("Work", names.into_iter()), "Copy of Work 2");
    assert_eq!(copy_name("Docs", names.into_iter()), "Copy of Docs");
    let long = "x".repeat(100);
    let first = copy_name(&long, std::iter::empty());
    assert_eq!(first.chars().count(), 100);
    let second = copy_name(&long, [first.as_str()].into_iter());
    assert!(second.ends_with(" 2") && second.chars().count() == 100);
}
