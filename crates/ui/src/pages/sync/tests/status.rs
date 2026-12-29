//! The status card in each state, its actions as they run, and the ⋯ menu.

use super::*;
use skillbinder_proto::{AppError, SyncAction};

/// The card's title, its main action's name, and its check's: Check now, or Try again.
fn card(world: &World) -> [Option<String>; 3] {
    let title = text(world, "sync-title");
    [
        title,
        world.name_of("sync-main"),
        world.name_of("sync-check"),
    ]
}

#[test]
fn each_state_shows_its_title_its_one_main_action_and_check_now() {
    let mut pull = connected(SyncState::NeedsPull);
    let theirs = vec![changed("pdf", ChangeKind::Changed, Reason::Updated)];
    pull.sync.incoming = incoming(theirs.clone());
    let mut both = to_push();
    both.sync.state = SyncState::NeedsSync;
    both.sync.incoming = incoming(theirs);
    let mut unreachable = connected(SyncState::Unreachable);
    unreachable.sync.last_error = Some(AppError::validation("Could not resolve host."));
    let now = "Check now";
    let cases = [
        (connected(SyncState::Synced), "Up to date", None, now),
        (
            to_push(),
            "2 skills changed on this device",
            Some("Push"),
            now,
        ),
        (pull, "1 skill changed on MacBook Air", Some("Pull"), now),
        (both, "Changes on both sides", Some("Sync"), now),
        (
            conflicted(),
            "2 skills changed on both sides",
            Some("Resolve…"),
            now,
        ),
        (unreachable, "Can't reach the remote", None, "Try again"),
    ];
    for (snapshot, title, main, check) in cases {
        let state = snapshot.sync.state;
        let world = sync(snapshot);
        let expected = [Some(title), main, Some(check)].map(|name| name.map(str::to_owned));
        assert_eq!(card(&world), expected, "{state:?}");
        assert!(world.shows("sync-more"), "{state:?}");
        assert!(!world.shows("sync-setup"), "{state:?}");
    }
}

#[test]
fn the_facts_name_the_remote_the_branch_and_this_device() {
    let world = sync(connected(SyncState::Synced));
    let facts = ["sync-remote", "sync-branch", "sync-device"].map(|key| text(&world, key));
    let facts = facts.each_ref().map(|fact| fact.as_deref());
    let expected = [Some("github.com/ada/skills"), Some("main"), Some(DEVICE)];
    assert_eq!(facts, expected);
}

#[test]
fn an_action_spins_with_the_rest_of_the_page_inactive_until_it_returns() {
    let mut world = sync(to_push());
    let rest = ["sync-check", "sync-more", "sync-discard-docx"];
    assert!(rest.iter().all(|key| !world.disabled(key)));
    click(&mut world, "sync-main");
    assert!(world.rt.state.gate.attempt.is_some(), "Push started");
    let mut running = to_push();
    running.syncing = Some(SyncAction::Push);
    world.publish(running);
    assert_eq!(world.name_of("sync-main").as_deref(), Some("Pushing…"));
    assert!(world.disabled("sync-main"));
    for key in rest {
        assert!(world.disabled(key), "{key}");
    }
    click(&mut world, "sync-more");
    assert!(!world.shows("sync-pull-only"), "the menu keeps shut");

    // Another action's button keeps its own name while this one runs.
    let mut checking = to_push();
    checking.syncing = Some(SyncAction::Refresh);
    world.publish(checking);
    assert_eq!(world.name_of("sync-main").as_deref(), Some("Push"));
    assert_eq!(world.name_of("sync-check").as_deref(), Some("Checking…"));

    // The engine of a world showing a snapshot has no Git, so the Push ends in its refusal.
    world.until("the Push returns", |rt| rt.state.gate.attempt.is_none());
    world.publish(to_push());
    assert!(world.shows("global-error"));
    assert!(!world.shows("toast-message"));
    assert!(rest.iter().all(|key| !world.disabled(key)));
}

#[test]
fn the_keyboards_focus_stays_on_check_now_through_its_check() {
    let mut world = sync(connected(SyncState::Synced));
    world.rt.update(|_, tx| tx.focus("sync-check", true));
    world.frame();
    world.press(rune::Key::Text(" ".to_owned()));
    let mut checking = connected(SyncState::Synced);
    checking.syncing = Some(SyncAction::Refresh);
    world.publish(checking);
    world.pass(0.5);
    world.until("the check returns", |rt| rt.state.gate.attempt.is_none());
    world.publish(connected(SyncState::Synced));
    world.pass(0.5);
    assert!(world.focus_within("sync-check"));
}

#[test]
fn the_keyboards_focus_stays_on_the_check_as_it_fails_and_recovers() {
    let mut world = sync(connected(SyncState::Synced));
    world.rt.update(|_, tx| tx.focus("sync-check", true));
    world.frame();
    let mut failed = connected(SyncState::Unreachable);
    failed.sync.last_error = Some(AppError::validation("Could not resolve host."));
    for (after, name) in [
        (failed, "Try again"),
        (connected(SyncState::Synced), "Check now"),
    ] {
        world.publish(after);
        world.pass(0.5);
        assert_eq!(world.name_of("sync-check").as_deref(), Some(name));
        assert!(world.focus_within("sync-check"), "{name}");
    }
}

#[test]
fn each_running_action_names_itself() {
    let mut pull = connected(SyncState::NeedsPull);
    pull.sync.incoming = incoming(vec![changed("pdf", ChangeKind::Added, Reason::Installed)]);
    let mut both = to_push();
    both.sync.state = SyncState::NeedsSync;
    let unreachable = connected(SyncState::Unreachable);
    for (mut snapshot, action, key, name) in [
        (pull, SyncAction::Pull, "sync-main", "Pulling…"),
        (both, SyncAction::Sync, "sync-main", "Syncing…"),
        (unreachable, SyncAction::Refresh, "sync-check", "Checking…"),
    ] {
        snapshot.syncing = Some(action);
        let world = sync(snapshot);
        assert_eq!(world.name_of(key).as_deref(), Some(name));
        assert!(world.disabled(key), "{name}");
    }
}

#[test]
fn a_failed_periodic_check_shows_on_the_card_with_no_toast_or_error() {
    let mut world = sync(connected(SyncState::Synced));
    let mut failed = connected(SyncState::Unreachable);
    failed.sync.last_error = Some(AppError::validation("Could not resolve host."));
    world.publish(failed);
    assert_eq!(
        text(&world, "sync-title").as_deref(),
        Some("Can't reach the remote")
    );
    assert_eq!(
        text(&world, "sync-line").as_deref(),
        Some("Could not resolve host.")
    );
    assert!(!world.shows("toast-message") && !world.shows("global-error"));
    assert_eq!(world.name_of("sync-check").as_deref(), Some("Try again"));

    click(&mut world, "sync-check");
    assert!(world.rt.state.gate.attempt.is_some(), "it checks again");
    world.publish(connected(SyncState::Synced));
    assert_eq!(text(&world, "sync-title").as_deref(), Some("Up to date"));
}

#[test]
fn the_menu_offers_pull_only_or_push_only_where_the_other_side_waits_for_nothing() {
    let mut pull = connected(SyncState::NeedsPull);
    pull.sync.incoming = incoming(vec![changed("pdf", ChangeKind::Added, Reason::Installed)]);
    let here = "Push or Sync first: this device has changes";
    let there = "Pull or Sync first: the remote has changes";
    for (snapshot, pulls, pushes) in [
        (connected(SyncState::Synced), (false, None), (false, None)),
        (to_push(), (false, Some(here)), (true, None)),
        (pull, (true, None), (false, Some(there))),
        (conflicted(), (false, Some(here)), (false, Some(there))),
    ] {
        let state = snapshot.sync.state;
        let mut world = sync(snapshot);
        click(&mut world, "sync-more");
        for (key, (able, why)) in [("sync-pull-only", pulls), ("sync-push-only", pushes)] {
            assert_eq!(!world.disabled(key), able, "{key}, {state:?}");
            assert_eq!(world.help_of(key).as_deref(), why, "{key}, {state:?}");
        }
    }
}

#[test]
fn the_menu_copies_the_remotes_url_and_opens_its_page() {
    let mut world = sync(connected(SyncState::Synced));
    choose(&mut world, "sync-copy-url");
    assert_eq!(
        text(&world, "toast-message").as_deref(),
        Some("Copied the remote URL")
    );
    choose(&mut world, "sync-open-web");
    assert_eq!(
        world.rt.take_url_requests(),
        ["https://github.com/ada/skills"]
    );
    assert!(!world.shows("sync-open-web"), "the menu closed");

    let mut local = connected(SyncState::Synced);
    if let Some(remote) = &mut local.sync.remote {
        remote.url = "file:///remotes/library.git".to_owned();
    }
    let mut world = sync(local);
    click(&mut world, "sync-more");
    assert!(world.shows("sync-copy-url") && !world.shows("sync-open-web"));
}

#[test]
fn the_sidebars_row_marks_what_waits_and_spins_while_it_syncs() {
    let marked = |world: &World| world.description_of("nav-sync");
    let mut world = World::showing(connected(SyncState::Synced));
    let quiet = marked(&world);
    world.publish(to_push());
    let waits = marked(&world);
    let mut running = to_push();
    running.syncing = Some(SyncAction::Push);
    world.publish(running);
    let busy = marked(&world);
    assert_ne!(quiet, waits);
    assert_ne!(waits, busy);
}

#[test]
fn in_the_smallest_window_a_long_state_leaves_its_actions_room() {
    let mut unreachable = connected(SyncState::Unreachable);
    let why = "Git operation failed. Check access and repository state. ".repeat(4);
    unreachable.sync.last_error = Some(AppError::validation(why.clone()));
    let mut world = World::showing_in((860.0, 588.0), unreachable);
    click(&mut world, "nav-sync");
    let rect = |key: &str| {
        let elements = world.rt.elements();
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.unwrap_or_else(|| panic!("{key} shows")).rect
    };
    let right = |rect: [f32; 4]| rect[0] + rect[2];
    assert!(right(rect("sync-line")) <= rect("sync-check")[0]);
    assert!(right(rect("sync-more")) <= right(rect("sync-status")));
}

#[test]
fn the_menu_stays_shut_once_its_remote_went_and_came_back() {
    let mut without_git = connected(SyncState::Synced);
    without_git.bootstrap.git_version = None;
    let mut disconnected = connected(SyncState::NotConfigured);
    disconnected.sync.remote = None;
    for gone in [disconnected, without_git] {
        let mut world = sync(connected(SyncState::Synced));
        click(&mut world, "sync-more");
        assert!(world.shows("sync-disconnect"));
        world.publish(gone);
        world.publish(connected(SyncState::Synced));
        assert!(!world.shows("sync-disconnect"));
    }
}
