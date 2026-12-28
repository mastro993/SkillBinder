//! The page in the app: its tabs and search, the switches and selects that save, Reveal, and the
//! Git row. Each section's own rows are tested beside it.

mod git;
mod narrowing;

use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use rune::{PathAction, PathRequest};
use skillbinder_proto::{AppSnapshot, Appearance, McpClientStatus};

/// Settings showing `snapshot`.
pub(super) fn settings(snapshot: AppSnapshot) -> World {
    let mut world = World::showing(snapshot);
    world.rt.click("nav-settings");
    world.frame();
    world
}

/// Settings on the test world's own engine.
fn live() -> World {
    let mut world = World::live();
    world.rt.click("nav-settings");
    world.frame();
    world
}

/// Waits until the reads that opening Settings starts have landed, then shows `clients` as read
/// and the command in the `state` given.
pub(super) fn reads(
    world: &mut World,
    state: skillbinder_proto::CommandLineState,
    clients: Vec<McpClientStatus>,
) {
    world.until("Settings reads the engine", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|window| {
            let page = &window.pages.settings;
            page.command_line.status().is_some() && page.mcp.is_read()
        })
    });
    world.rt.update(move |s, _| {
        if let Some(page) = super::page(s) {
            page.command_line.show(state);
            page.mcp.show(clients);
        }
    });
    world.frame();
}

/// The appearance the preferences hold once saved.
fn saved(world: &World) -> Appearance {
    world.rt.state.snapshot.preferences.appearance
}

#[test]
fn settings_opens_on_every_section_in_order() {
    let world = settings(Fixture::new().build());
    assert!(!world.shows("unported"));
    let sections = ["general", "agents", "library", "updates", "troubleshooting"];
    let titles = sections.map(|name| world.text_of(&format!("settings-{name}-title")));
    assert_eq!(
        titles.each_ref().map(|title| title.as_deref()),
        [
            Some("General"),
            Some("Agents"),
            Some("Library & sync"),
            Some("Updates"),
            Some("Troubleshooting")
        ]
    );
}

#[test]
fn the_menu_bar_switch_takes_the_icon_down_and_puts_it_up() {
    let mut world = live();
    let tray = world.tray.clone();
    assert!(tray.up());
    assert!(world.has_state("settings-tray", "checked"));
    world.rt.click("settings-tray");
    world.frame();
    assert!(
        !world.has_state("settings-tray", "checked"),
        "it shows at once"
    );
    world.until("the icon goes", |_| !tray.up());
    assert_eq!(world.quits(), 0, "the window is open, so the app runs on");
    world.rt.click("settings-tray");
    world.until("the icon comes back", |_| tray.up());
    assert!(world.has_state("settings-tray", "checked"));
}

#[test]
fn the_theme_applies_at_once_stays_applied_as_it_saves_and_outlives_a_relaunch() {
    let mut world = live();
    let page = |world: &World| {
        let elements = world.rt.elements();
        let column = elements.iter().find(|e| e.key.as_deref() == Some("column"));
        column.and_then(|column| column.effective_fill)
    };
    let light = page(&world);
    world.rt.click("settings-theme-trigger");
    world.frame();
    assert!(world.shows_text("Dark"));
    world.rt.click("settings-theme-option-Dark");
    world.frame();
    let dark = page(&world);
    assert_ne!(dark, light, "the page turns dark before the save lands");
    for _ in 0..200 {
        if saved(&world) == Appearance::Dark {
            break;
        }
        world.block_on(async { tokio::time::sleep(std::time::Duration::from_millis(5)).await });
        world.frame();
        assert_eq!(page(&world), dark, "and stays dark while it does");
    }
    assert_eq!(saved(&world), Appearance::Dark);
    assert!(
        !world.shows("settings-theme-option-Dark"),
        "the menu closed"
    );
    let world = world.relaunch();
    assert_eq!(page(&world), dark);
}

#[test]
fn the_sidebars_toggle_flips_what_shows_and_saves_it() {
    let mut world = World::live();
    let name = |world: &World| world.name_of("sidebar-appearance");
    // The headless system is light.
    assert_eq!(name(&world).as_deref(), Some("Switch to dark theme"));
    world.rt.click("sidebar-appearance");
    world.frame();
    assert_eq!(name(&world).as_deref(), Some("Switch to light theme"));
    world.until("the choice saves", |rt| {
        rt.state.snapshot.preferences.appearance == Appearance::Dark
    });
    assert_eq!(name(&world).as_deref(), Some("Switch to light theme"));
    world.rt.click("sidebar-appearance");
    world.until("light follows the system again", |rt| {
        rt.state.snapshot.preferences.appearance == Appearance::System
    });
    assert_eq!(name(&world).as_deref(), Some("Switch to dark theme"));
}

#[test]
fn reveal_shows_the_library_folder_and_the_logs_in_the_file_manager() {
    let mut snapshot = Fixture::new().build();
    snapshot.bootstrap.library_path = "/home/library".to_owned();
    snapshot.bootstrap.logs_path = "/home/logs".to_owned();
    let mut world = settings(snapshot);
    assert_eq!(
        world.text_of("settings-library-path").as_deref(),
        Some("/home/library")
    );
    for (tab, key, path) in [
        ("library", "settings-reveal-library", "/home/library"),
        ("troubleshooting", "reveal-logs", "/home/logs"),
    ] {
        world.rt.click(&format!("settings-{tab}-tab"));
        world.frame();
        world.rt.click(key);
        world.frame();
        let asked: Vec<PathRequest> = world.rt.take_path_requests();
        let asked = asked
            .iter()
            .map(|asked| (asked.path.to_str(), asked.action));
        let expected = (Some(path), PathAction::Reveal);
        assert_eq!(asked.collect::<Vec<_>>(), [expected]);
    }
}

#[test]
fn storage_and_the_remote_are_facts() {
    let mut snapshot = Fixture::new().build();
    let world = settings(snapshot.clone());
    let value = |world: &World, key: &str| world.text_of(key);
    assert_eq!(
        value(&world, "settings-storage-value").as_deref(),
        Some("Writable")
    );
    assert_eq!(
        value(&world, "settings-remote-value").as_deref(),
        Some("Local only")
    );
    snapshot.bootstrap.storage_writable = false;
    let world = settings(snapshot);
    assert_eq!(
        value(&world, "settings-storage-value").as_deref(),
        Some("Read-only")
    );
    assert_eq!(
        value(&world, "settings-storage-detail").as_deref(),
        Some("SkillBinder can't save changes to the library folder.")
    );
}
