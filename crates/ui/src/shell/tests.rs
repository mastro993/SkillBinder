use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;

#[test]
fn a_page_not_on_rune_yet_names_itself_in_its_place() {
    let mut world = World::showing(Fixture::new().build());
    world.rt.click("nav-sync");
    world.frame();
    let shown = world.text_of("unported");
    assert_eq!(shown.as_deref(), Some("Sync is not on this build yet."));
    world.rt.click("nav-library");
    world.frame();
    assert!(!world.shows("unported"));
    assert!(world.shows("library"));
}
