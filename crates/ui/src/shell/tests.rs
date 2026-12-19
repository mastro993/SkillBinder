use crate::snapshot_query::fixture::Fixture;
use crate::state::{Nav, Route};
use crate::testing::World;
use skillbinder_proto::{SkillId, WorkspaceId};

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

#[test]
fn going_back_to_a_page_whose_subject_is_gone_lands_on_library() {
    let mut world = World::showing(Fixture::new().build());
    let state = &mut world.rt.state;
    let gone = Route::Workspace(WorkspaceId::new());
    state.navigate(|nav| nav.go(gone) && nav.go(Route::Sync));
    state.navigate(Nav::back);
    assert_eq!(
        state.window.as_ref().map(|w| w.nav.route()),
        Some(&Route::Library)
    );
    state.navigate(|nav| nav.go(Route::Skill(SkillId("deleted".into()))));
    assert_eq!(
        state.window.as_ref().map(|w| w.nav.route()),
        Some(&Route::Library)
    );
}
