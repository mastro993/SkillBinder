mod rows;

use crate::snapshot_query::fixture::{Fixture, agents};
use crate::testing::World;
use skillbinder_design::tokens::opacity;
use skillbinder_proto::{AppSnapshot, UpdateCheck};

/// Claude Code is yours; pdf is active for it and filed in Work, sql and zip are inactive, and
/// zip has an update.
fn library() -> AppSnapshot {
    Fixture::new()
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .folder("work", "Work")
        .skill("pdf", "Read PDFs.", Some("work"))
        .hold("pdf", "default", agents(&["claude-code"]))
        .skill("sql", "Write SQL.", None)
        .skill("zip", "Zip files.", None)
        .update("zip", UpdateCheck::Available)
        .build()
}

fn rows(world: &World) -> Vec<String> {
    world.keys("skill-row-")
}

#[test]
fn the_segments_the_updates_chip_and_the_search_narrow_the_list_with_their_counts() {
    let mut world = World::showing(library());
    assert_eq!(
        rows(&world),
        ["skill-row-pdf", "skill-row-sql", "skill-row-zip"]
    );
    let counts: Vec<_> = (0..3)
        .map(|index| world.text_of(&format!("library-filter-count-{index}")))
        .collect();
    assert_eq!(
        counts,
        [Some("3".into()), Some("1".into()), Some("2".into())]
    );
    assert_eq!(
        world.text_of("library-filter-updates-count").as_deref(),
        Some("1")
    );
    world.rt.click("library-filter-active");
    world.frame();
    assert_eq!(rows(&world), ["skill-row-pdf"]);
    world.rt.click("library-filter-inactive");
    world.frame();
    assert_eq!(rows(&world), ["skill-row-sql", "skill-row-zip"]);
    world.rt.click("library-filter-updates");
    world.frame();
    assert_eq!(
        rows(&world),
        ["skill-row-zip"],
        "Updates applies with the segment"
    );
    world.rt.click("library-filter-all");
    world.rt.click("library-filter-updates");
    world.frame();
    world.rt.click_by_role("textbox", "Search");
    world.rt.paste("SQ");
    world.frame();
    assert_eq!(rows(&world), ["skill-row-sql"], "the search ignores case");
}

#[test]
fn narrowed_to_nothing_it_says_so_and_clear_filters_keeps_the_folder_tab() {
    let mut world = World::showing(library());
    world.rt.click("folder-work");
    world.frame();
    world.rt.click("library-filter-inactive");
    world.frame();
    assert!(rows(&world).is_empty());
    assert!(world.shows("skill-list-no-match"));
    assert_eq!(
        world.text_of("skill-list-no-match-title").as_deref(),
        Some("No skills match")
    );
    world.rt.click("skill-list-clear-filters");
    world.frame();
    assert_eq!(
        rows(&world),
        ["skill-row-pdf"],
        "only the folder tab narrows it"
    );
    assert!(!world.shows("skill-list-no-match"));
}

#[test]
fn list_and_grid_show_the_same_skills_each_with_its_place_trigger() {
    let mut world = World::showing(library());
    let triggers = ["place-pdf", "place-sql", "place-zip"];
    assert!(triggers.iter().all(|key| world.shows(key)));
    world.rt.click("skill-list-view-grid");
    world.frame();
    assert!(rows(&world).is_empty());
    assert_eq!(
        world.keys("skill-card-"),
        ["skill-card-pdf", "skill-card-sql", "skill-card-zip"]
    );
    assert!(triggers.iter().all(|key| world.shows(key)));
    world.rt.click("skill-list-view-list");
    world.frame();
    assert_eq!(rows(&world).len(), 3);
}

#[test]
fn a_row_opens_its_skill() {
    let mut world = World::showing(library());
    world.rt.click_by_role("button", "sql");
    world.frame();
    let route = world
        .rt
        .state
        .window
        .as_ref()
        .map(|window| window.nav.route().clone());
    assert_eq!(
        route,
        Some(crate::state::Route::Skill(
            crate::snapshot_query::fixture::id("sql")
        ))
    );
}

#[test]
fn switching_back_before_the_first_save_lands_keeps_the_last_layout() {
    use skillbinder_proto::LibraryView::List;
    let saved =
        |rt: &rune::Runtime<crate::state::State>| rt.state.snapshot.preferences.library_view;
    let mut world = World::live();
    world.until("the library loads", |rt| {
        rt.state.snapshot.library.is_some()
    });
    world.rt.click("skill-list-view-grid");
    world.frame();
    world.rt.click("skill-list-view-list");
    world.frame();
    world.until("the last pick stands in for nothing", |rt| {
        rt.state
            .window
            .as_ref()
            .is_some_and(|window| window.pages.list.picked.is_none())
    });
    assert_eq!(saved(&world.rt), List);
    let mut world = world.relaunch();
    world.until("the library loads", |rt| {
        rt.state.snapshot.library.is_some()
    });
    assert_eq!(saved(&world.rt), List, "the last pick survives a relaunch");
}

#[test]
fn an_empty_library_or_folder_says_so() {
    let world = World::showing(Fixture::new().build());
    assert_eq!(
        world.text_of("library-empty-title").as_deref(),
        Some("No skills in your library yet")
    );
    let mut world = World::showing(Fixture::new().folder("work", "Work").build());
    world.rt.click("folder-work");
    world.frame();
    assert_eq!(
        world.text_of("library-empty-title").as_deref(),
        Some("No skills in Work")
    );
}

#[test]
fn a_preset_holding_no_skill_says_so_above_the_list() {
    let world = World::showing(library());
    assert!(!world.shows("library-none-active"));
    let idle = Fixture::new().skill("sql", "Write SQL.", None).build();
    let world = World::showing(idle);
    assert_eq!(
        world.text_of("library-none-active").as_deref(),
        Some("No skills active in Default")
    );
}

#[test]
fn a_folder_tag_shows_under_all_skills_only() {
    let mut world = World::showing(library());
    assert_eq!(world.keys("tag").len(), 1, "pdf is in Work");
    world.rt.click("folder-work");
    world.frame();
    assert!(world.keys("tag").is_empty());
}

#[test]
fn an_inactive_skills_folder_tag_fades_with_its_slug() {
    let filed = Fixture::new()
        .folder("work", "Work")
        .skill("sql", "Write SQL.", Some("work"))
        .build();
    let world = World::showing(filed);
    let elements = world.rt.elements();
    let tag = elements.iter().find(|e| e.key.as_deref() == Some("tag"));
    assert_eq!(tag.map(|tag| tag.opacity), Some(opacity::INACTIVE));
}

#[test]
fn a_narrow_window_folds_the_segments_into_a_menu_and_drops_the_folder_tag() {
    let mut world = World::showing(library());
    world.rt.set_viewport((560.0, 728.0), 1.0);
    world.frame();
    world.frame();
    assert!(
        world.shows("library-filters"),
        "the segments fold into a button"
    );
    assert!(!world.shows("library-filter"));
    assert!(world.shows("library-filter-updates") && world.shows("skill-list-view"));
    let name = world
        .rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("library-filters"));
    assert_eq!(
        name.and_then(|e| e.accessible_name).as_deref(),
        Some("Show: All")
    );
    assert_eq!(world.text_of("library-filters-count").as_deref(), Some("3"));
    assert!(
        world.keys("tag").is_empty(),
        "a narrow row has no folder tag"
    );
    world.rt.click("library-filters");
    world.frame();
    assert!(world.has_state("library-filters-all", "checked"));
    world.rt.click("library-filters-active");
    world.frame();
    assert_eq!(rows(&world), ["skill-row-pdf"]);
    assert_eq!(world.text_of("library-filters-count").as_deref(), Some("1"));
}

#[test]
fn each_segment_shows_its_whole_label_beside_its_count() {
    let world = World::showing(library());
    let k = skillbinder_design::kit::kit(false);
    let font = rune::TextStyle {
        line_height: k.text_size(13.0),
        ..k.ty.ui
    };
    let elements = world.rt.elements();
    for (key, label) in [
        ("library-filter-all", "All"),
        ("library-filter-active", "Active"),
        ("library-filter-inactive", "Inactive"),
    ] {
        let segment = elements
            .iter()
            .find(|element| element.key.as_deref() == Some(key));
        let Some(segment) = segment else {
            panic!("{key} is not on screen");
        };
        let shown = elements
            .iter()
            .filter(|element| element.path.starts_with(&segment.path))
            .find(|element| element.text.as_deref() == Some(label));
        let Some(shown) = shown else {
            panic!("{label} is not on screen");
        };
        let whole = rune::text::measure(label, &[], font, None).0;
        assert!(shown.rect[2] + 0.5 >= whole, "{label} is cut short");
    }
}

#[test]
fn on_a_wide_window_the_toolbar_lines_up_with_the_list() {
    let mut world = World::showing(library());
    world.rt.set_viewport((2400.0, 900.0), 1.0);
    world.frame();
    let left = |key: &str| {
        let elements = world.rt.elements();
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.map(|element| element.rect[0])
    };
    assert!(left("skill-list").is_some_and(|x| x > 0.0));
    assert_eq!(left("skill-list-toolbar"), left("skill-list"));
}

#[test]
fn a_tile_wider_than_a_narrow_list_keeps_its_folder_tag() {
    let mut world = World::showing(library());
    world.rt.set_viewport((560.0, 728.0), 1.0);
    world.frame();
    world.rt.click("skill-list-view-grid");
    world.frame();
    world.frame();
    assert!(!world.keys("tag").is_empty());
}

#[test]
fn a_long_folder_name_is_cut_short_before_it_takes_its_skills_name() {
    let filed = Fixture::new()
        .folder("ops", "Operations handbooks for the platform team")
        .skill("commit-messages", "Write commits.", Some("ops"))
        .build();
    let mut world = World::showing(filed);
    world.rt.click("skill-list-view-grid");
    world.frame();
    world.frame();
    let shown = world.rt.elements();
    let keyed = |key: &str| shown.iter().find(|e| e.key.as_deref() == Some(key));
    let name = shown
        .iter()
        .find(|e| e.text.as_deref() == Some("commit-messages"));
    let (Some(tile), Some(tag), Some(name)) =
        (keyed("skill-card-commit-messages"), keyed("tag"), name)
    else {
        panic!("the tile shows its name and its tag");
    };
    let right = |e: &rune::ElementInfo| e.rect[0] + e.rect[2];
    assert!(right(tag) <= right(tile), "the tag ends inside");
    assert!(
        name.rect[2] >= tile.rect[2] / 3.0,
        "{} points",
        name.rect[2]
    );
}

#[test]
fn a_tiles_placement_button_stays_inside_its_tile() {
    use crate::snapshot_query::fixture::dirs;
    use skillbinder_design::library::TILE_PADDING;
    let mut fixture = Fixture::new();
    for (id, name) in [
        ("claude-code", "Claude Code"),
        ("cursor", "Cursor"),
        ("cline", "Cline"),
        ("windsurf", "Windsurf"),
    ] {
        let dir = format!(".{id}/skills");
        fixture = fixture.agent(id, name, &dir, &dir, true);
    }
    let snapshot = fixture
        .skill("pdf", "Read PDFs.", None)
        .hold(
            "pdf",
            "default",
            agents(&["claude-code", "cursor", "cline", "windsurf"]),
        )
        .skill("sql", "Write SQL.", None)
        .workspace("customer-portal", &[".claude-code/skills"])
        .ws_hold("customer-portal", "pdf", dirs(&[".claude-code/skills"]))
        .build();
    let mut world = World::showing(snapshot);
    world.rt.click("skill-list-view-grid");
    world.frame();
    for width in (720..=1400).step_by(40) {
        world.rt.set_viewport((width as f32, 728.0), 1.0);
        world.frame();
        world.frame();
        let elements = world.rt.elements();
        let right = |key: &str| {
            let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
            found.map(|element| element.rect[0] + element.rect[2])
        };
        let (Some(trigger), Some(tile)) = (right("place-pdf"), right("skill-card-pdf")) else {
            panic!("pdf's tile is not on screen at {width}");
        };
        assert!(
            trigger <= tile - TILE_PADDING + 0.5,
            "at {width} the button ends at {trigger}, past its tile's {tile}"
        );
        let chip = right("place-workspaces-pdf");
        assert!(
            chip.is_some_and(|chip| chip <= trigger),
            "at {width} the workspace's name gives way inside the button"
        );
    }
}
