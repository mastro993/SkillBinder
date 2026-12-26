//! The sidebar's toggle, Back and Forward, folding sections, and its width.

use super::{create_preset, row_key, settled};
use crate::preferences;
use crate::snapshot_query::fixture::places;
use crate::state::{Route, State, menu};
use crate::testing::World;
use rune::{Key, MenuItem, Runtime, Shortcut};
use skillbinder_proto::SidebarSection;

const TOGGLE: &str = "sidebar-toggle-button";

fn route(rt: &Runtime<State>) -> Option<Route> {
    rt.state
        .window
        .as_ref()
        .map(|window| window.nav.route().clone())
}

fn open(world: &World) -> bool {
    world.rt.state.sidebar.pane.is_open()
}

/// The app menu's item titled `title`.
fn menu_item(title: &str) -> MenuItem<State> {
    let found = menu().into_iter().find(|item| item.title() == title);
    let Some(item) = found else {
        panic!("the app menu holds {title}");
    };
    item
}

/// Chooses the app menu's item titled `title`, as its shortcut does.
fn choose(world: &mut World, title: &str) {
    let item = menu_item(title);
    world
        .rt
        .update(move |s, tx| assert!(item.invoke(s, tx), "{title} runs"));
    world.frame();
}

/// Clicks the middle of the element keyed `key` whose path holds `within`.
fn click_within(world: &mut World, within: &str, key: &str) {
    let elements = world.rt.elements();
    let found = elements.iter().find(|element| {
        element.key.as_deref() == Some(key) && element.path.contains(within) && !element.exiting
    });
    let Some(found) = found else {
        panic!("{key} shows in {within}");
    };
    let [x, y, w, h] = found.rect;
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    world.rt.pointer_down(x, y);
    world.rt.pointer_up(x, y);
    world.frame();
}

#[test]
fn the_toggle_hides_the_sidebar_moves_its_controls_to_the_page_and_saves_it() {
    let mut world = World::live();
    assert!(open(&world));
    assert!(world.shows("sidebar-band"));
    assert!(!world.shows("page-controls"));
    world.rt.click("sidebar-toggle-button");
    world.pass(1.0);
    assert!(!open(&world));
    assert!(
        world.shows("page-controls"),
        "the page's header holds the controls"
    );
    world.until("the choice is saved", |rt| {
        rt.state.snapshot.preferences.sidebar_collapsed
    });
    // ⌘B, and View > Toggle Sidebar, bring it back.
    choose(&mut world, "Toggle Sidebar");
    world.pass(1.0);
    assert!(open(&world));
    assert!(!world.shows("page-controls"));
    world.until("the choice is saved", |rt| {
        !rt.state.snapshot.preferences.sidebar_collapsed
    });
}

#[test]
fn the_keyboard_follows_the_toggle_and_skips_the_hidden_sidebar() {
    let mut world = World::live();
    world
        .rt
        .update(|_, tx| tx.focus_in("sidebar-band", TOGGLE, true));
    world.frame();
    assert!(world.focus_within("sidebar-band"));
    world.press(Key::Text(" ".into()));
    world.pass(1.0);
    assert!(!open(&world));
    assert!(
        world.focus_within("page-controls"),
        "focus moves to the page's toggle"
    );
    for _ in 0..40 {
        world.press(Key::Tab);
        let elements = world.rt.elements();
        let focused = elements.iter().find(|element| element.focused);
        let path = focused
            .map(|element| element.path.clone())
            .unwrap_or_default();
        assert!(
            !path.contains("sidebar-pane"),
            "Tab skips the hidden sidebar: {path}"
        );
    }
    world
        .rt
        .update(|_, tx| tx.focus_in("page-controls", TOGGLE, true));
    world.frame();
    world.press(Key::Text(" ".into()));
    world.pass(1.0);
    assert!(open(&world));
    assert!(
        world.focus_within("sidebar-band"),
        "focus moves back to the band"
    );
}

#[test]
fn the_toggle_waits_while_the_strip_shows() {
    let mut world = World::live();
    let work = create_preset(&mut world, "Work");
    world.rt.click(&row_key(&work));
    world.frame();
    assert!(world.shows("activation-strip-layer"));
    assert!(world.disabled("sidebar-toggle-button"));
    choose(&mut world, "Toggle Sidebar");
    assert!(open(&world), "⌘B is refused while the strip shows");
    settled(&mut world);
    world.until("the strip ends", |rt| {
        rt.state.window.as_ref().is_some_and(|w| w.strip.is_none())
    });
    choose(&mut world, "Toggle Sidebar");
    assert!(!open(&world), "⌘B works once the strip ends");
}

#[test]
fn back_and_forward_follow_the_history_and_wait_without_it() {
    let mut world = World::live();
    assert!(world.disabled("go-back"), "no page to go back to");
    assert!(world.disabled("go-forward"));
    let start = route(&world.rt);
    world.rt.click("nav-settings");
    world.frame();
    assert_eq!(route(&world.rt), Some(Route::Settings));
    assert!(!world.disabled("go-back"));
    world.rt.click("go-back");
    world.frame();
    assert_eq!(route(&world.rt), start);
    assert!(!world.disabled("go-forward"));
    // ⌘] and ⌘[.
    choose(&mut world, "Forward");
    assert_eq!(route(&world.rt), Some(Route::Settings));
    choose(&mut world, "Back");
    assert_eq!(route(&world.rt), start);
}

#[test]
fn the_app_menu_answers_the_sidebar_shortcuts() {
    for (title, keys) in [
        ("Toggle Sidebar", "mod+b"),
        ("Back", "mod+["),
        ("Forward", "mod+]"),
    ] {
        let Ok(shortcut) = keys.parse::<Shortcut>() else {
            panic!("{keys} is a shortcut");
        };
        assert_eq!(
            menu_item(title).key_equivalent_shortcut(),
            Some(&shortcut),
            "{title} answers {keys}"
        );
    }
}

#[test]
fn a_sections_title_folds_it_and_the_fold_is_saved() {
    let mut world = World::live();
    create_preset(&mut world, "Work");
    assert!(world.shows("preset-create"));
    click_within(&mut world, "section-Presets", "section-header");
    world.pass(1.0);
    assert!(
        !world.shows(&row_key(&super::default_id())),
        "the rows fold away"
    );
    world.until("the fold is saved", |rt| {
        let folded = &rt.state.snapshot.preferences.folded_sections;
        folded.contains(&SidebarSection::Presets)
    });
    // "+" unfolds the section it adds to.
    world.rt.click("preset-create");
    world.pass(1.0);
    assert!(world.shows(&row_key(&super::default_id())));
    assert!(world.focus_within("preset-name-field"));
    world.press(rune::Key::Escape);
    world.until("the unfold is saved", |rt| {
        let folded = &rt.state.snapshot.preferences.folded_sections;
        !folded.contains(&SidebarSection::Presets)
    });
}

#[test]
fn a_dragged_grip_resizes_the_sidebar_within_its_range_and_saves_the_width() {
    let mut world = World::live();
    let before = world.rt.state.sidebar.pane.width();
    let Some((x, y)) = world.rt.find("sidebar-grip") else {
        panic!("the grip shows");
    };
    world.rt.pointer_down(x, y);
    world.frame();
    world.rt.pointer_move(x + 20.0, y);
    world.frame();
    world.rt.pointer_move(x + 40.0, y);
    world.frame();
    world.rt.pointer_up(x + 40.0, y);
    world.frame();
    let after = world.rt.state.sidebar.pane.width();
    assert!(after > before, "{after} > {before}");
    world.until("the width is saved", move |rt| {
        (rt.state.snapshot.preferences.sidebar_width - after).abs() < f32::EPSILON
    });
    world.rt.pointer_down(x + 40.0, y);
    world.frame();
    world.rt.pointer_move(x + 600.0, y);
    world.frame();
    world.rt.pointer_up(x + 600.0, y);
    world.frame();
    let widest = world.rt.state.sidebar.pane.width();
    assert!(widest <= skillbinder_design::sidebar::MAX_WIDTH);
}

#[test]
fn preference_saves_are_queued_in_order_before_they_return() {
    let mut world = World::live();
    // No task runs between the saves and the relaunch, so only writes already queued are stored.
    world.rt.update(|s, _| {
        for width in [250.0, 260.0, 270.0] {
            preferences::save(s, |preferences| preferences.sidebar_width = width, |_| {});
        }
    });
    let world = world.relaunch();
    let width = world.rt.state.sidebar.pane.width();
    assert!((width - 270.0).abs() < f32::EPSILON, "{width}");
}

#[test]
fn back_waits_for_an_open_dialog_to_close() {
    let mut world = World::showing(places().build());
    world.rt.click("nav-workspace-atlas-web");
    world.frame();
    let page = route(&world.rt);
    world.rt.click("add-skill");
    world.frame();
    choose(&mut world, "Back");
    assert!(world.shows("skill-picker-dialog"), "the picks stay");
    assert_eq!(route(&world.rt), page);
    world.press(Key::Escape);
    choose(&mut world, "Back");
    assert_eq!(route(&world.rt), Some(Route::Library));
}
