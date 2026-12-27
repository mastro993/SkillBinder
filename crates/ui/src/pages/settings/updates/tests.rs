use super::super::tests::settings;
use super::{Action, Status, channel_line, status};
use crate::snapshot_query::fixture::Fixture;
use crate::state::State;
use crate::testing::World;
use rune::Runtime;
use rune::machine::Seq;
use skillbinder_proto::{
    AppSnapshot, AppUpdateSnapshot, AppUpdateState, AppVersion, CannotInstall, Channel,
    CheckFailure, SyncAction,
};

/// 2027-01-15T08:00:00Z.
const NOW: u64 = 1_800_000_000;
const NOTES: &str = "https://example.invalid/v0.2.0";

fn version(text: &str) -> AppVersion {
    text.parse().unwrap_or_else(|_| panic!("{text} parses"))
}

fn update(current: &str, channel: Channel, state: AppUpdateState) -> AppUpdateSnapshot {
    AppUpdateSnapshot {
        current: version(current),
        channel,
        auto_check: true,
        state,
        last_checked: None,
        outside_applications: false,
        offer_applications_menu: false,
        updated: None,
    }
}

fn idle(last_failure: Option<CheckFailure>) -> AppUpdateState {
    AppUpdateState::Idle { last_failure }
}

fn ready() -> AppUpdateState {
    AppUpdateState::Ready {
        version: version("0.2.0"),
        notes_url: NOTES.to_owned(),
    }
}

/// Settings on its Updates tab, showing the fixture with `state` as `change` changes it.
fn updates_with(state: AppUpdateState, change: impl FnOnce(&mut AppSnapshot)) -> World {
    let mut snapshot = Fixture::new().build();
    snapshot.app_update.state = state;
    change(&mut snapshot);
    let mut world = settings(snapshot);
    world.rt.click("settings-updates-tab");
    world.frame();
    world
}

fn updates(state: AppUpdateState) -> World {
    updates_with(state, |_| {})
}

fn line(world: &World) -> Option<String> {
    world.text_of("settings-update-status")
}

#[test]
fn every_state_reads_its_row_of_rule_18() {
    let check_now = || Action::CheckNow { enabled: true };
    let waits = || Action::CheckNow { enabled: false };
    let version = version("0.2.0");
    let downloading = |percent| AppUpdateState::Downloading { version, percent };
    let restart = Action::Restart {
        notes_url: NOTES.to_owned(),
    };
    let cases = [
        (
            AppUpdateState::Off,
            "Updates are off in this build.",
            Action::None,
        ),
        (idle(None), "Not checked yet", check_now()),
        (
            idle(Some(CheckFailure::Offline)),
            "Couldn't check for updates. Check your connection.",
            check_now(),
        ),
        (
            idle(Some(CheckFailure::Failed)),
            "Couldn't check for updates.",
            check_now(),
        ),
        (AppUpdateState::Checking, "Checking…", waits()),
        (downloading(None), "Downloading 0.2.0…", waits()),
        (downloading(Some(42)), "Downloading 0.2.0… 42%", waits()),
        (ready(), "SkillBinder 0.2.0 is ready.", restart),
    ];
    for (state, expected, expected_action) in cases {
        let read = status(&update("0.1.0", Channel::Stable, state.clone()), NOW);
        let Status { line, action, .. } = read;
        assert_eq!((line.as_str(), action), (expected, expected_action));
    }
    let checked = |ago| {
        let mut update = update("0.1.0", Channel::Stable, idle(None));
        update.last_checked = Some(NOW - ago);
        status(&update, NOW).line
    };
    assert_eq!(checked(300), "Up to date · checked 5 minutes ago");
    assert_eq!(checked(3 * 86_400), "Up to date · checked 3 days ago");
}

#[test]
fn a_download_only_update_says_why_under_its_line_and_opens_its_page() {
    let not_installed = match cfg!(windows) {
        true => "This copy wasn't installed by the SkillBinder installer.",
        false => "Download it from the release page.",
    };
    let outside = "Move SkillBinder to Applications to update automatically.";
    for (reason, detail) in [
        (CannotInstall::OutsideApplications, outside),
        (
            CannotInstall::NotWritable,
            "SkillBinder can't write to its folder.",
        ),
        (CannotInstall::NotInstalled, not_installed),
    ] {
        let mut world = updates(AppUpdateState::DownloadOnly {
            version: version("0.2.0"),
            notes_url: NOTES.to_owned(),
            reason,
        });
        let shown = line(&world);
        assert_eq!(shown.as_deref(), Some("SkillBinder 0.2.0 is available."));
        let shown = world.text_of("settings-update-detail");
        assert_eq!(shown.as_deref(), Some(detail));
        for key in ["settings-download", "settings-whats-new"] {
            world.rt.click(key);
            world.frame();
            assert_eq!(world.rt.take_url_requests(), [NOTES], "{key}");
        }
    }
}

#[test]
fn a_beta_build_on_stable_says_when_it_moves() {
    let moves = |current, channel| channel_line(&update(current, channel, idle(None)));
    assert_eq!(
        moves("0.1.1-beta.12", Channel::Stable).as_deref(),
        Some("You'll move to Stable at its first release after 0.1.1-beta.12.")
    );
    assert_eq!(moves("0.1.1-beta.12", Channel::Beta), None);
    assert_eq!(moves("0.1.0", Channel::Stable), None);
}

#[test]
fn it_shows_the_version_the_channel_the_switch_and_the_status() {
    let world = updates(idle(None));
    let running = world.text_of("settings-version");
    assert_eq!(running.as_deref(), Some("0.1.0"));
    assert!(world.has_state("settings-channel-stable", "checked"));
    assert!(world.has_state("settings-auto-check", "checked"));
    assert_eq!(line(&world).as_deref(), Some("Not checked yet"));
    assert!(!world.disabled("settings-check-now"));
    let world = updates(AppUpdateState::Off);
    assert!(!world.shows("settings-auto-check"), "an unstamped build");
    assert!(!world.shows("settings-check-now"));
}

#[test]
fn check_now_waits_while_a_check_or_a_download_runs() {
    let downloading = AppUpdateState::Downloading {
        version: version("0.2.0"),
        percent: Some(42),
    };
    for (state, shown) in [
        (AppUpdateState::Checking, "Checking…"),
        (downloading, "Downloading 0.2.0… 42%"),
    ] {
        let world = updates(state);
        assert_eq!(line(&world).as_deref(), Some(shown));
        assert!(world.disabled("settings-check-now"));
    }
}

#[test]
fn restart_waits_for_running_work_and_says_until_when() {
    let mut world = updates(ready());
    assert!(!world.disabled("settings-restart"));
    assert_eq!(world.help_of("settings-restart"), None);
    world.rt.click("settings-whats-new");
    world.frame();
    assert_eq!(world.rt.take_url_requests(), [NOTES]);
    let attempt = Seq::new().next();
    world.rt.update(move |s, _| s.gate.attempt = Some(attempt));
    world.frame();
    assert!(world.disabled("settings-restart"), "the window's own work");

    let world = updates_with(ready(), |s| s.syncing = Some(SyncAction::Push));
    assert!(world.disabled("settings-restart"));
    let until = world.help_of("settings-restart");
    assert_eq!(until.as_deref(), Some("Available when Push finishes"));
}

#[test]
fn the_channel_saves_on_the_engine() {
    let mut world = World::live();
    world.rt.click("nav-settings");
    world.frame();
    world.rt.click("settings-updates-tab");
    world.frame();
    let channel = |rt: &Runtime<State>| rt.state.snapshot.app_update.channel;
    let (key, other) = match channel(&world.rt) {
        Channel::Stable => ("settings-channel-beta", Channel::Beta),
        Channel::Beta => ("settings-channel-stable", Channel::Stable),
    };
    world.rt.click(key);
    world.until("the channel changes", move |rt| channel(rt) == other);
    world.frame();
    assert!(world.has_state(key, "checked"));
}
