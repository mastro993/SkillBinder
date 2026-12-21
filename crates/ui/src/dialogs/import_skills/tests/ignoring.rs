//! Ignore, Ignore all, the Ignored group, and Stop ignoring (criterion 5). The engine refuses
//! an ignore its own scan never found, so each save lands through the dialog's own landing,
//! with the snapshot the save publishes.

use super::super::ignore::{ignored, stopped};
use super::{check, dialog, found, land, open, scan, version, world};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::FoundImport;

/// The skills found: two by your agents, two in the workspace `web`.
fn four() -> FoundImport {
    found(vec![
        version("review", true),
        version("lint", true),
        version("storybook", false),
        version("tdd", false),
    ])
}

/// The snapshot an ignore saved, with `slugs` ignored.
fn saved(world: &mut World, slugs: &[&str]) {
    let mut snapshot = Fixture::new().workspace("web", &[".agents/skills"]).build();
    snapshot.scan = Some(four().scan);
    snapshot.ignored = slugs
        .iter()
        .map(|slug| ((*slug).to_owned(), (*slug).to_owned()))
        .collect();
    world.publish(snapshot);
}

fn ticked(world: &World, key: &str) -> bool {
    let ticks = dialog(world).ticked.as_ref();
    ticks.is_some_and(|ticked| ticked.contains(key))
}

#[test]
fn ignored_rows_move_to_a_collapsed_group_and_stop_ignoring_returns_them_ticked() {
    let mut world = world(&four(), &[]);
    open(&mut world, four());
    let opened = dialog(&world).opened;
    let ignore = world.rt.find_by_role("button", "Ignore review");
    assert!(ignore.is_ok(), "each row's Ignore names its skill");
    assert_eq!(
        world.help_of("import-ignore-review").as_deref(),
        Some("Don't offer this skill again")
    );

    world.rt.click("import-ignore-review");
    world.frame();
    assert!(!ticked(&world, "review"), "its tick drops at once");
    saved(&mut world, &["review"]);
    world
        .rt
        .update(move |s, _| ignored(s, opened, Ok(()), None));
    world.frame();
    assert!(!world.shows("import-row-review"));
    assert_eq!(world.text_of("import-ignored-count").as_deref(), Some("1"));
    assert!(
        !world.shows("import-ignored-row-review"),
        "the Ignored group starts closed"
    );
    assert!(world.shows("import-flash-0"), "its header flashes");
    let last = world.keys("import-");
    let group = last.iter().position(|key| key == "import-ignored");
    let rows = last.iter().rposition(|key| key.starts_with("import-row-"));
    assert!(group > rows, "the Ignored group closes the list");

    assert_eq!(
        world.help_of("import-ignore-group-1").as_deref(),
        Some("Don't offer these 2 skills again")
    );
    world.rt.click("import-ignore-group-1");
    world.frame();
    assert!(!ticked(&world, "storybook") && !ticked(&world, "tdd"));
    saved(&mut world, &["review", "storybook", "tdd"]);
    world
        .rt
        .update(move |s, _| ignored(s, opened, Ok(()), None));
    world.frame();
    assert_eq!(world.text_of("import-ignored-count").as_deref(), Some("3"));
    assert!(world.shows("import-flash-1"), "each flash plays anew");

    world.rt.click("import-ignored-toggle");
    world.frame();
    assert_eq!(
        world.text_of("import-found-in-storybook").as_deref(),
        Some("Found in ~/code/web/.agents/skills")
    );
    let stop = world.rt.find_by_role("button", "Stop ignoring storybook");
    assert!(stop.is_ok());
    world.rt.click("import-stop-ignoring-storybook");
    saved(&mut world, &["review", "tdd"]);
    world
        .rt
        .update(move |s, _| stopped(s, opened, Ok(()), "storybook".to_owned(), true));
    world.frame();
    assert!(world.shows("import-row-storybook"));
    assert_eq!(
        check(&world, "import-check-storybook"),
        "ticked",
        "it comes back ticked"
    );
    assert!(
        world.shows("import-flash-2"),
        "the row brought back flashes"
    );
}

#[test]
fn a_search_opens_the_ignored_group_and_ignoring_everything_says_none_are_new() {
    let mut world = world(&four(), &["review", "lint", "storybook", "tdd"]);
    open(&mut world, four());
    assert_eq!(
        world.text_of("import-nothing").as_deref(),
        Some("No new skills found.")
    );
    assert!(world.keys("import-row-").is_empty());
    assert!(world.keys("import-ignored-row-").is_empty());
    assert!(world.disabled("import-apply"));

    world.rt.click_by_role("textbox", "Search found skills");
    world.rt.paste("tdd");
    world.frame();
    assert_eq!(
        world.keys("import-ignored-row-"),
        ["import-ignored-row-tdd"]
    );
    assert!(!world.shows("import-no-match"));
}

#[test]
fn a_refused_ignore_keeps_the_row_and_says_why() {
    let mut world = world(&four(), &[]);
    open(&mut world, four());
    let opened = dialog(&world).opened;
    let refusal = skillbinder_proto::AppError::storage();
    let message = refusal.message.clone();
    world
        .rt
        .update(move |s, _| ignored(s, opened, Err(refusal), None));
    world.frame();
    assert!(world.shows("import-row-review"));
    assert!(world.shows_text(&message));
}

#[test]
fn a_save_that_lands_after_its_dialog_closed_leaves_the_next_one_alone() {
    let mut world = world(&four(), &["storybook"]);
    open(&mut world, four());
    let closed = dialog(&world).opened;
    world.rt.click("import-ignored-toggle");
    world.frame();
    world.rt.click("import-stop-ignoring-storybook");
    world.press(Key::Escape);
    world.frame();
    scan(&mut world);

    saved(&mut world, &[]);
    world
        .rt
        .update(move |s, _| stopped(s, closed, Ok(()), "storybook".to_owned(), true));
    world.frame();
    assert_eq!(
        dialog(&world).ticked,
        None,
        "nothing is ticked before its list"
    );
    assert_eq!(dialog(&world).flash, None);
    land(&mut world, Ok(four()));
    for key in ["review", "lint", "storybook", "tdd"] {
        assert!(ticked(&world, key), "{key} is ticked by default");
    }
}
