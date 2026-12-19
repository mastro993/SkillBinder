use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;

#[test]
fn library_lists_its_skills_and_the_search_narrows_them() {
    let snapshot = Fixture::new()
        .skill("pdf", "Read PDFs.", None)
        .skill("sql", "Write SQL.", None)
        .build();
    let mut world = World::showing(snapshot);
    assert_eq!(world.keys("skill-"), ["skill-pdf", "skill-sql"]);
    world.rt.click_by_role("textbox", "Search skills");
    world.rt.paste("PD");
    world.frame();
    assert_eq!(
        world.keys("skill-"),
        ["skill-pdf"],
        "the search ignores case"
    );
    world.rt.paste("x");
    world.frame();
    assert!(world.keys("skill-").is_empty());
    assert!(world.shows_text("No skills match the search."));
}

#[test]
fn an_empty_library_says_so() {
    let world = World::showing(Fixture::new().build());
    assert!(world.shows_text("No skills here yet."));
}
