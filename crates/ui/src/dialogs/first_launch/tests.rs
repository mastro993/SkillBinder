use super::{FirstLaunch, Offer, first, landed};
use crate::dialogs::DialogState;
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use rune::Key;
use skillbinder_engine::EngineConfig;

/// Launched from Downloads, on macOS.
fn from_downloads(config: &mut EngineConfig) {
    config.placement.bundle = Some(config.home.join("Downloads/SkillBinder.app"));
}

/// Launched as an AppImage, on Linux.
fn as_an_appimage(config: &mut EngineConfig) {
    config.placement.appimage = Some(config.home.join("skillbinder.AppImage"));
}

fn runs(world: &World) -> bool {
    let window = world.rt.state.window.as_ref();
    window.is_some_and(|window| window.dialog.holds())
}

#[test]
fn a_launch_asks_to_move_or_to_add_itself_to_the_menu_or_nothing() {
    let asked = |outside, menu| {
        let mut update = Fixture::new().build().app_update;
        update.outside_applications = outside;
        update.offer_applications_menu = menu;
        match first(&update) {
            DialogState::FirstLaunch(FirstLaunch { offer, .. }) => Some(offer),
            _ => None,
        }
    };
    assert_eq!(asked(true, false), Some(Offer::MoveToApplications));
    assert_eq!(asked(false, true), Some(Offer::ApplicationsMenu));
    assert_eq!(asked(false, false), None);
}

#[test]
fn outside_applications_it_asks_over_onboarding_once_per_launch() {
    let mut world = World::fresh(from_downloads);
    world.frame();
    assert!(world.shows("onboarding"));
    assert!(world.shows_text("Move SkillBinder to Applications?"));
    let body = world.text_of("move-to-applications-body");
    let expected = "SkillBinder updates itself only from your Applications folder.";
    assert_eq!(body.as_deref(), Some(expected));
    world.rt.click("move-to-applications-not-now");
    world.pass(1.0);
    assert!(!world.shows("move-to-applications-body"));
    let _ = world.rt.request_close();
    world.frame();
    world.rt.update(|s, _| s.open_window());
    world.frame();
    assert!(!world.shows("move-to-applications-body"), "asked already");
    let mut world = world.relaunch();
    world.frame();
    assert!(world.shows("move-to-applications-body"), "the next launch");
}

#[test]
fn a_move_that_fails_says_so_in_the_dialog_and_the_app_goes_on() {
    // No bundle is there to copy, so the move fails.
    let mut world = World::fresh(from_downloads);
    world.frame();
    world.rt.click("move-to-applications-accept");
    world.frame();
    assert!(runs(&world));
    assert!(world.disabled("move-to-applications-not-now"));
    world.press(Key::Escape);
    assert!(world.shows("move-to-applications-body"), "it stays open");
    world.until("the move fails", |rt| {
        rt.find("move-to-applications-failed").is_some()
    });
    let failed = world.text_of("move-to-applications-failed");
    let expected = "Couldn't move SkillBinder. Drag it to Applications yourself.";
    assert_eq!(failed.as_deref(), Some(expected));
    assert!(!world.shows("global-error"), "the dialog says it");
    world.rt.click("move-to-applications-not-now");
    world.pass(1.0);
    assert!(!world.shows("move-to-applications-body"));
    assert!(world.shows("onboarding"));
}

#[test]
fn moved_the_dialog_stays_until_the_app_quits() {
    let mut world = World::fresh(from_downloads);
    world.rt.update(|s, _| {
        super::edit(s, |dialog| dialog.pending = true);
        landed(s, Offer::MoveToApplications, true);
    });
    world.frame();
    assert!(runs(&world));
    assert!(world.shows("move-to-applications-body"));
}

#[test]
fn an_add_that_fails_says_so_in_the_dialog() {
    let mut world = World::fresh(as_an_appimage);
    world.rt.update(|s, _| {
        super::edit(s, |dialog| dialog.pending = true);
        landed(s, Offer::ApplicationsMenu, false);
    });
    world.frame();
    let failed = world.text_of("applications-menu-failed");
    let expected = "Couldn't add SkillBinder to the applications menu.";
    assert_eq!(failed.as_deref(), Some(expected));
    assert!(!runs(&world), "it takes another try");
}

#[test]
fn the_applications_menu_question_is_asked_once_whichever_way_it_is_answered() {
    for (answer, key) in [
        ("added", Some("applications-menu-accept")),
        ("declined", Some("applications-menu-not-now")),
        ("closed", None),
    ] {
        let mut world = World::fresh(as_an_appimage);
        world.frame();
        assert!(world.shows_text("Add SkillBinder to your applications menu?"));
        match key {
            Some(key) => {
                world.rt.click(key);
            }
            None => world.press(Key::Escape),
        }
        world.until(answer, |rt| {
            let asks = rt.state.snapshot.app_update.offer_applications_menu;
            rt.state.gate.attempt.is_none() && !asks
        });
        world.pass(1.0);
        assert!(!world.shows("applications-menu-body"), "{answer}");
        assert!(!world.shows("global-error"), "{answer}");
        let mut world = world.relaunch();
        world.frame();
        assert!(!world.shows("applications-menu-body"), "{answer}");
    }
}
