use crate::snapshot_query::fixture::Fixture;
use crate::state::{Nav, Route};
use crate::testing::World;
use rune::{ChromeInsets, Cursor};
use skillbinder_proto::{SkillId, WorkspaceId};

/// The holds a native check runs exist only in `native-test` builds (ADR 0046).
#[cfg(not(feature = "native-test"))]
#[test]
fn an_ordinary_build_has_no_test_controls() {
    let world = World::showing(Fixture::new().build());
    assert!(world.shows("library"));
    assert!(!world.shows("test-controls"));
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

#[test]
fn the_headers_actions_stay_clear_of_the_windows_caption_buttons() {
    let mut snapshot = Fixture::new().build();
    snapshot.bootstrap.git_version = Some("2.47.0".to_owned());
    let mut world = World::showing(snapshot);
    let mut insets = ChromeInsets::default();
    insets.trailing = 138.0;
    insets.height = skillbinder_design::HEADER_HEIGHT;
    world.rt.set_chrome_insets(insets);
    world.frame();
    let right = |key: &str| {
        let elements = world.rt.elements();
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.map_or_else(|| panic!("{key} shows"), |e| e.rect[0] + e.rect[2])
    };
    assert!(
        right("library-check-updates") <= right("header") - insets.trailing,
        "the check sits left of the caption buttons"
    );
    world.rt.click("library-check-updates");
    world.frame();
    assert!(world.rt.state.window.is_some(), "the click closed nothing");
}

#[test]
fn a_long_error_reads_across_its_notice() {
    let mut world = World::showing(Fixture::new().build());
    let message = "Git operation failed. Check access and repository state.";
    let error = skillbinder_proto::AppError::validation(message);
    world.rt.update(move |s, _| s.show_error(error));
    world.frame();
    let elements = world.rt.elements();
    let notice = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("global-error"));
    let width = notice.map(|notice| notice.rect[2]);
    assert_eq!(width, Some(skillbinder_design::page::NOTICE_WIDTH));
}

#[test]
fn the_hand_shows_over_every_control_a_press_runs_and_the_arrow_over_a_disabled_one() {
    let mut world = World::showing(Fixture::new().skill("pdf", "Read PDFs.", None).build());
    for key in ["nav-library", "library-filter-all", "skill-row-pdf"] {
        assert_eq!(world.cursor_over(key), Cursor::Pointer, "{key}");
    }
    let disabled = "library-check-updates-needs-git";
    assert!(world.disabled(disabled));
    assert_eq!(world.cursor_over(disabled), Cursor::Default);
    world.rt.click("nav-settings");
    world.frame();
    assert_eq!(world.cursor_over("settings-search"), Cursor::Text);
}
