use crate::activity::{Activity, Landing};
use crate::snapshot_query::fixture::Fixture;
use crate::strip::block;
use crate::testing::World;
use skillbinder_proto::{
    AppError, AppSnapshot, AppUpdateState, AppVersion, CannotInstall, SyncAction,
};
use tokio::sync::oneshot;

const NOTES: &str = "https://example.invalid/v0.2.0";

fn version(text: &str) -> AppVersion {
    text.parse().unwrap_or_else(|_| panic!("{text} parses"))
}

fn at(state: AppUpdateState) -> AppSnapshot {
    let mut snapshot = Fixture::new().build();
    snapshot.app_update.state = state;
    snapshot
}

fn ready(newer: &str) -> AppSnapshot {
    at(AppUpdateState::Ready {
        version: version(newer),
        notes_url: NOTES.to_owned(),
    })
}

fn title(world: &World) -> Option<String> {
    let shown = world.shows("app-update-notice-title");
    shown.then(|| world.text_of("app-update-notice-title"))?
}

fn line(world: &World) -> Option<String> {
    world.text_of("app-update-notice-line")
}

fn reopen(world: &mut World) {
    let _ = world.rt.request_close();
    world.frame();
    assert!(world.rt.state.window.is_none());
    world.rt.update(|s, _| s.open_window());
    world.frame();
}

#[test]
fn a_ready_update_offers_restart_and_a_newer_one_replaces_it() {
    let mut world = World::showing(ready("0.2.0"));
    assert_eq!(title(&world).as_deref(), Some("SkillBinder 0.2.0 is ready"));
    assert_eq!(
        line(&world).as_deref(),
        Some("Restart now, or it installs when you quit.")
    );
    assert!(!world.disabled("app-update-notice-restart"));
    world.publish(ready("0.3.0"));
    assert_eq!(title(&world).as_deref(), Some("SkillBinder 0.3.0 is ready"));
    let mut syncing = ready("0.3.0");
    syncing.syncing = Some(SyncAction::Pull);
    world.publish(syncing);
    assert!(world.disabled("app-update-notice-restart"));
    let until = world.help_of("app-update-notice-restart");
    assert_eq!(until.as_deref(), Some("Available when Sync finishes"));
}

#[test]
fn dismissed_it_stays_hidden_for_the_launch_even_in_a_window_opened_again() {
    let mut world = World::showing(ready("0.2.0"));
    reopen(&mut world);
    assert!(title(&world).is_some(), "closing the window is no answer");

    let mut world = World::showing(ready("0.2.0"));
    world.rt.click("app-update-notice-dismiss");
    world.pass(1.0);
    assert_eq!(title(&world), None);
    reopen(&mut world);
    assert_eq!(title(&world), None);
}

#[test]
fn a_download_only_update_says_why_and_download_opens_its_page_and_hides_it() {
    let mut world = World::showing(at(AppUpdateState::DownloadOnly {
        version: version("0.2.0"),
        notes_url: NOTES.to_owned(),
        reason: CannotInstall::OutsideApplications,
    }));
    let shown = title(&world);
    assert_eq!(shown.as_deref(), Some("SkillBinder 0.2.0 is available"));
    assert_eq!(
        line(&world).as_deref(),
        Some("Move SkillBinder to Applications to update automatically.")
    );
    world.rt.click("app-update-notice-download");
    world.pass(1.0);
    assert_eq!(world.rt.take_url_requests(), [NOTES]);
    assert_eq!(title(&world), None);
}

#[test]
fn it_waits_for_onboarding_and_for_the_progress_strip() {
    let mut first = ready("0.2.0");
    first.bootstrap.onboarding.finished = false;
    assert_eq!(title(&World::showing(first)), None);

    let mut world = World::showing(ready("0.2.0"));
    let (returns, returned) = oneshot::channel::<()>();
    world.rt.update(move |s, _| {
        let switching = Activity::Switching {
            preset: "Review".to_owned(),
        };
        let switch = async move {
            let _ = returned.await;
            Err::<Landing, _>(AppError::storage())
        };
        block(s, switching, switch, |_, _| {});
    });
    world.pass(1.0);
    assert_eq!(title(&world), None, "taken down while the strip is up");
    let _ = returns.send(());
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    world.frame();
    assert!(title(&world).is_some(), "and back once it ends");
}

#[test]
fn the_first_launch_of_a_newer_version_says_so_once_with_release_notes() {
    let mut updated = Fixture::new().build();
    updated.app_update.updated = Some(NOTES.to_owned());
    let mut world = World::showing(updated);
    world.frame();
    let toast = |world: &World| world.text_of("toast-message");
    let shown = toast(&world);
    assert_eq!(shown.as_deref(), Some("Updated to SkillBinder 0.1.0"));
    world.rt.click_by_role("button", "Release notes");
    world.pass(1.0);
    assert_eq!(world.rt.take_url_requests(), [NOTES]);
    assert_eq!(toast(&world), None, "it closes the toast");
    reopen(&mut world);
    assert_eq!(toast(&world), None, "once per launch");
}
