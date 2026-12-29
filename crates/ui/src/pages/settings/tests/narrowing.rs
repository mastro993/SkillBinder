//! The header's tabs and its search, which narrow the page to a section or to the rows they find.

use super::{live, reads, settings};
use crate::pages::settings::catalog::Section;
use crate::pages::settings::shown_tab;
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::CommandLineState;

const SECTIONS: [&str; 5] = [
    "settings-general",
    "settings-agents",
    "settings-library",
    "settings-updates",
    "settings-troubleshooting",
];

/// The sections the page shows.
fn shown(world: &World) -> Vec<&'static str> {
    SECTIONS
        .into_iter()
        .filter(|section| world.shows(section))
        .collect()
}

fn search(world: &mut World, text: &str) {
    world.rt.update(|s, _| {
        if let Some(page) = crate::pages::settings::page(s) {
            page.search = Default::default();
        }
    });
    world.rt.click("settings-search");
    world.frame();
    world.rt.paste(text);
    world.frame();
}

#[test]
fn a_tab_shows_only_its_section_without_its_label_and_all_shows_every_one() {
    let mut world = settings(Fixture::new().build());
    assert_eq!(shown(&world), SECTIONS);
    assert!(world.has_state("settings-all-tab", "selected"));
    world.rt.click("settings-updates-tab");
    world.frame();
    assert_eq!(shown(&world), ["settings-updates"]);
    assert!(!world.shows("settings-updates-title"), "its tab names it");
    assert!(world.has_state("settings-updates-tab", "selected"));
    world.rt.click("settings-all-tab");
    world.frame();
    assert_eq!(shown(&world), SECTIONS);
}

#[test]
fn the_search_keeps_matching_rows_and_turns_off_the_tabs_it_hides() {
    let mut world = settings(Fixture::new().build());
    search(&mut world, "menu");
    assert_eq!(shown(&world), ["settings-general"]);
    assert_eq!(
        world.keys("settings-tray-row"),
        [
            "settings-tray-row",
            "settings-tray-row-title",
            "settings-tray-row-detail"
        ]
    );
    assert!(!world.shows("settings-theme-row"), "only the matching row");
    assert!(world.disabled("settings-updates-tab"));
    assert!(!world.disabled("settings-general-tab"));
    assert!(!world.disabled("settings-all-tab"));
}

#[test]
fn clearing_the_search_puts_the_groups_before_a_match_back_apart_from_it() {
    let mut world = live();
    reads(&mut world, CommandLineState::NotInstalled, Vec::new());
    search(&mut world, "other agents");
    assert!(world.shows("settings-mcp-other"));
    assert!(!world.shows("settings-agents-none"));
    // Each frame fails on groups Rune can't tell apart.
    search(&mut world, " ");
    assert!(world.shows("settings-agents-none"));
    assert!(world.shows("settings-mcp-other"));
}

#[test]
fn a_chosen_tab_without_a_match_shows_all_until_the_search_clears() {
    let mut world = settings(Fixture::new().build());
    world.rt.click("settings-updates-tab");
    world.frame();
    search(&mut world, "channel");
    assert_eq!(shown(&world), ["settings-updates"]);
    assert!(!world.shows("settings-elsewhere"));
    search(&mut world, "logs");
    assert_eq!(shown(&world), ["settings-troubleshooting"]);
    assert_eq!(
        world.text_of("settings-elsewhere").as_deref(),
        Some("No match in Updates · showing all")
    );
    search(&mut world, "zzz");
    assert_eq!(shown(&world), Vec::<&str>::new());
    assert!(!world.shows("settings-elsewhere"));
    assert_eq!(
        world.text_of("settings-none-title").as_deref(),
        Some("No settings found")
    );
    assert_eq!(
        world.text_of("settings-none-description").as_deref(),
        Some("Nothing matches “zzz”.")
    );
    search(&mut world, " ");
    assert_eq!(shown(&world), ["settings-updates"], "back on the tab");
}

#[test]
fn leaving_settings_clears_the_search_and_returns_to_all() {
    let mut world = settings(Fixture::new().build());
    world.rt.click("settings-agents-tab");
    world.frame();
    search(&mut world, "agent");
    world.rt.click("nav-library");
    world.frame();
    world.rt.click("nav-settings");
    world.frame();
    assert_eq!(shown(&world), SECTIONS);
    assert!(world.has_state("settings-all-tab", "selected"));
}

#[test]
fn a_chosen_tab_shows_while_the_search_finds_something_in_it() {
    let (general, agents) = (Section::General, Section::Agents);
    assert_eq!(shown_tab(Some(agents), &[general, agents]), Some(agents));
    assert_eq!(shown_tab(Some(agents), &[general]), None);
    assert_eq!(shown_tab(Some(agents), &[]), None);
    assert_eq!(shown_tab(None, &Section::ALL), None, "All stays All");
}
