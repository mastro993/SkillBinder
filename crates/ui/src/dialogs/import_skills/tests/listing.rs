//! Opening, the grouped list, the cap, and the search (criteria 1 to 4).

use super::super::Phase;
use super::{DIALOG, check, dialog, found, land, name_of, open, scan, version, world};
use crate::testing::World;
use rune::Key;
use skillbinder_proto::{AppError, ValidationStatus};

#[test]
fn scan_opens_at_once_and_with_nothing_found_says_so_with_close() {
    let mut world = World::live();
    let named = world
        .rt
        .find_by_role("button", "Scan for skills, 0 not in library");
    assert!(
        named.is_ok(),
        "the header's Scan for skills names its count"
    );
    world.rt.click("library-empty-scan");
    world.frame();
    assert!(
        world.shows("import-scanning"),
        "the empty library's opens it too"
    );
    world.until("the scan finds nothing", |rt| {
        rt.find("import-empty").is_some()
    });
    assert_eq!(
        world.text_of("import-empty").as_deref(),
        Some("No new skills found.")
    );
    assert!(!world.shows("import-apply"));
    world.rt.click("import-close");
    world.frame();
    assert!(!world.shows(DIALOG));
}

#[test]
fn a_failed_scan_offers_retry_and_close() {
    let shown = found(vec![version("review", true)]);
    let mut world = world(&shown, &[]);
    scan(&mut world);
    let failure = AppError::storage();
    let reason = format!("Couldn't scan: {}", failure.message);
    land(&mut world, Err(failure));
    assert_eq!(world.text_of("import-failed"), Some(reason));
    assert!(world.shows("import-close"));
    world.rt.click("import-retry");
    world.frame();
    assert!(world.shows("import-scanning"), "Retry scans again");
    land(&mut world, Ok(shown));
    assert!(world.shows("import-row-review"));
}

#[test]
fn rows_group_by_place_with_tri_state_checks_and_inactive_rows() {
    let mut lint = version("lint", true);
    lint.validation = ValidationStatus::Invalid;
    let mut blocked = version("blocked", true);
    blocked.validation = ValidationStatus::Blocked;
    let mut empty = version("empty", true);
    empty.file_count = 0;
    let candidates = vec![
        version("review", true),
        lint,
        blocked,
        empty,
        version("storybook", false),
        version("tdd", false),
    ];
    let mut world = world(&found(candidates), &[]);
    let named = world
        .rt
        .find_by_role("button", "Scan for skills, 6 not in library");
    assert!(named.is_ok(), "the header counts the found skills");
    open(&mut world, found_again());

    let rows = world.keys("import-row-");
    assert_eq!(
        rows,
        ["review", "lint", "blocked", "empty", "storybook", "tdd"]
            .map(|key| format!("import-row-{key}"))
    );
    assert_eq!(world.text_of("import-group-count-0").as_deref(), Some("4"));
    assert_eq!(world.text_of("import-group-count-1").as_deref(), Some("2"));
    assert!(world.shows_text("Your agents") && world.shows_text("web"));
    assert_eq!(check(&world, "import-check-review"), "ticked");
    assert_eq!(
        check(&world, "import-check-lint"),
        "unticked",
        "an invalid one starts unticked"
    );
    assert!(world.disabled("import-check-blocked") && world.disabled("import-check-empty"));
    assert_eq!(check(&world, "import-check-all"), "partly");
    assert_eq!(check(&world, "import-check-group-0"), "partly");
    assert_eq!(check(&world, "import-check-group-1"), "ticked");
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import 3 skills")
    );

    world.rt.click("import-row-blocked");
    world.rt.click("import-check-lint");
    world.frame();
    assert_eq!(
        check(&world, "import-check-blocked"),
        "unticked",
        "an inactive row stays"
    );
    assert_eq!(check(&world, "import-check-group-0"), "ticked");
    assert!(world.shows("import-acknowledge"));
    assert!(
        world.disabled("import-apply"),
        "an invalid tick needs its acknowledgement"
    );
    world.rt.click("import-acknowledge");
    world.frame();
    assert!(!world.disabled("import-apply"));
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import 4 skills")
    );

    world.rt.click("import-row-review");
    world.rt.click("import-check-group-1");
    world.frame();
    assert_eq!(
        check(&world, "import-check-review"),
        "unticked",
        "a press on the row ticks it"
    );
    assert_eq!(check(&world, "import-check-group-1"), "unticked");
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import 1 skill")
    );

    /// The same skills, as the dialog's preparation finds them.
    fn found_again() -> skillbinder_proto::FoundImport {
        let mut lint = version("lint", true);
        lint.validation = ValidationStatus::Invalid;
        let mut blocked = version("blocked", true);
        blocked.validation = ValidationStatus::Blocked;
        let mut empty = version("empty", true);
        empty.file_count = 0;
        found(vec![
            version("review", true),
            lint,
            blocked,
            empty,
            version("storybook", false),
            version("tdd", false),
        ])
    }
}

#[test]
fn over_one_import_s_worth_ticked_the_cap_shows_and_import_is_inactive() {
    let candidates = (0..502)
        .map(|n| version(&format!("s{n:03}"), true))
        .collect();
    let shown = found(candidates);
    let mut world = world(&shown, &[]);
    open(&mut world, shown);
    assert_eq!(
        check(&world, "import-check-all"),
        "ticked",
        "the first 500 tick"
    );
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import 500 skills")
    );
    assert!(!world.shows("import-cap"));

    world.rt.click_by_role("textbox", "Search found skills");
    world.rt.paste("s501");
    world.frame();
    world.rt.click("import-check-s501");
    world.frame();
    assert_eq!(
        world.text_of("import-cap").as_deref(),
        Some("Import at most 500 at a time.")
    );
    assert!(world.disabled("import-apply"));
}

#[test]
fn a_search_narrows_the_rows_while_select_all_still_covers_hidden_ticks() {
    let shown = found(vec![
        version("review", true),
        version("lint", true),
        version("tdd", false),
    ]);
    let mut world = world(&shown, &[]);
    open(&mut world, shown);
    world.rt.click_by_role("textbox", "Search found skills");
    world.rt.paste("REVIEW");
    world.frame();
    assert_eq!(world.keys("import-row-"), ["import-row-review"]);
    assert_eq!(
        world.text_of("import-hidden").as_deref(),
        Some("2 selected not shown")
    );
    assert_eq!(check(&world, "import-check-all"), "ticked");
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import 3 skills")
    );

    world.rt.click("import-check-all");
    world.frame();
    assert!(
        dialog(&world)
            .ticked
            .as_ref()
            .is_some_and(|ticked| ticked.is_empty())
    );
    assert!(
        !world.shows("import-hidden"),
        "Select all unticks the hidden ones too"
    );
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import skills")
    );

    world.rt.click_by_role("textbox", "Search found skills");
    world.press(Key::End);
    world.rt.paste("zzz");
    world.frame();
    assert!(world.keys("import-row-").is_empty());
    assert_eq!(
        world.text_of("import-no-match-title").as_deref(),
        Some("No skills match 'reviewzzz'")
    );
    assert!(matches!(dialog(&world).phase, Phase::Ready(_)));
}
