//! History: its days, an opened change, Restore and Bring back, a merge's choices, Show more, and
//! what flashes.

use super::*;
use skillbinder_proto::{AppError, Choice, Side};

const DAY: u64 = 86_400;

fn edit(slug: &str) -> ChangedSkill {
    changed(slug, ChangeKind::Changed, Reason::Updated)
}

/// Today's change to `pdf` and `docx`, over last week's to `pdf` and `sql`, which it removed.
fn two_days() -> Vec<SyncChange> {
    let mut old = change(
        "old",
        None,
        vec![
            edit("pdf"),
            changed("sql", ChangeKind::Removed, Reason::Outside),
        ],
    );
    old.at -= 7 * DAY;
    vec![
        change("new", Some(DEVICE), vec![edit("pdf"), edit("docx")]),
        old,
    ]
}

#[test]
fn changes_group_by_day_each_with_its_device_and_its_skills() {
    let mut world = sync(connected(SyncState::Synced));
    assert!(!world.shows("sync-history"), "nothing is read yet");
    read(&mut world, page(two_days(), None));
    assert_eq!(
        text(&world, "sync-history-title").as_deref(),
        Some("History")
    );
    assert_eq!(text(&world, "sync-day-0-heading").as_deref(), Some("Today"));
    assert!(world.shows("sync-day-1-heading") && !world.shows("sync-day-2-heading"));
    let device = |commit| text(&world, &format!("sync-change-{commit}-device"));
    assert_eq!(device("new").as_deref(), Some(DEVICE));
    assert_eq!(device("old").as_deref(), Some("Before device names"));
    assert!(world.shows("sync-change-new-device-tag"));
    assert!(world.shows("sync-change-new-chip-docx"));
    assert!(!world.shows("sync-history-more"));
    let name = world.name_of("sync-change-old-head").unwrap_or_default();
    assert!(name.starts_with("Before device names, ") && name.ends_with(", 2 skills"));
}

#[test]
fn a_change_past_four_skills_counts_the_rest() {
    let mut world = sync(connected(SyncState::Synced));
    let six = ["a", "b", "c", "d", "e", "f"].map(edit).to_vec();
    read(&mut world, page(vec![change("six", None, six)], None));
    assert_eq!(world.keys("sync-change-six-chip-").len(), 8, "four, marked");
    assert_eq!(
        text(&world, "sync-change-six-more").as_deref(),
        Some("+2 more")
    );
}

#[test]
fn an_opened_change_offers_restore_or_bring_back_and_marks_the_current_version() {
    let mut world = sync(connected(SyncState::Synced));
    read(&mut world, page(two_days(), None));
    assert!(!world.shows("sync-change-new-current-pdf"));
    click(&mut world, "sync-change-new-head");
    click(&mut world, "sync-change-old-head");
    assert!(world.has_state("sync-change-new-head", "expanded"));
    for slug in ["pdf", "docx"] {
        let current = text(&world, &format!("sync-change-new-current-{slug}"));
        assert_eq!(current.as_deref(), Some("Current version"));
    }
    assert!(!world.shows("sync-restore-new-pdf"));
    let name = world.name_of("sync-restore-old-pdf");
    assert_eq!(name.as_deref(), Some("Restore pdf"));
    assert!(world.shows_text("Restore this version"));
    assert!(
        world.shows("sync-restore-old-sql") && world.shows_text("Bring back"),
        "a removed skill has no current version"
    );

    click(&mut world, "sync-restore-old-sql");
    assert!(world.shows_text("Bring back sql?"));
    assert_eq!(
        world.name_of("sync-dialog-confirm").as_deref(),
        Some("Bring back")
    );
    click(&mut world, "sync-dialog-cancel");
    assert!(!world.shows("sync-dialog-confirm"));
    assert!(world.focus_within("sync-restore-old-sql"));

    click(&mut world, "sync-change-new-head");
    assert!(!world.shows("sync-change-new-current-pdf"), "it closes");
}

#[test]
fn a_change_still_opens_while_an_action_runs_with_its_restore_inactive() {
    let mut running = connected(SyncState::Synced);
    running.syncing = Some(skillbinder_proto::SyncAction::Push);
    let mut world = sync(running);
    read(&mut world, page(two_days(), None));
    click(&mut world, "sync-change-old-head");
    assert!(world.has_state("sync-change-old-head", "expanded"));
    assert!(world.disabled("sync-restore-old-pdf"));
    click(&mut world, "sync-change-old-head");
    assert!(!world.shows("sync-restore-old-pdf"), "it closes");
}

#[test]
fn a_merge_says_what_it_kept_and_restores_the_version_it_did_not() {
    let mut merge = change("merge", Some(DEVICE), vec![edit("docx")]);
    let choice = |slug: &str, side, device: &str, unpicked: Option<&str>| Choice {
        slug: slug.to_owned(),
        side,
        device: Some(device.to_owned()),
        unpicked: unpicked.map(str::to_owned),
    };
    merge.choices = vec![
        choice("pdf", Side::Local, DEVICE, None),
        choice("sql", Side::Remote, OTHER, Some("second-parent")),
    ];
    let mut world = sync(connected(SyncState::Synced));
    read(&mut world, page(vec![merge], None));
    click(&mut world, "sync-change-merge-head");
    let kept = |slug| text(&world, &format!("sync-change-merge-kept-{slug}"));
    assert_eq!(kept("pdf").as_deref(), Some("Kept Studio's pdf"));
    assert_eq!(kept("sql").as_deref(), Some("Kept MacBook Air's sql"));
    assert!(!world.shows("sync-restore-merge-pdf"));
    assert!(world.shows("sync-restore-merge-sql"));
    assert!(world.shows_text("Restore Studio's version"));
}

#[test]
fn show_more_reads_the_next_page_after_the_shown_one() {
    let mut world = sync(connected(SyncState::Synced));
    let [new, old] = two_days().try_into().unwrap_or_else(|_| unreachable!());
    read(&mut world, page(vec![new], Some("new")));
    assert_eq!(
        world.name_of("sync-history-more").as_deref(),
        Some("Show more")
    );
    click(&mut world, "sync-history-more");
    assert!(world.disabled("sync-history-more"));
    read(&mut world, page(vec![old], None));
    assert!(world.shows("sync-change-new") && world.shows("sync-change-old"));
    assert!(!world.shows("sync-history-more"));
    assert!(world.keys("flash-").is_empty(), "older changes are not new");
}

#[test]
fn a_moved_library_is_read_again_and_what_it_adds_flashes_until_the_page_is_left() {
    let mut world = sync(connected(SyncState::Synced));
    let [new, old] = two_days().try_into().unwrap_or_else(|_| unreachable!());
    read(&mut world, page(vec![old.clone()], None));
    assert!(
        world.keys("flash-").is_empty(),
        "the first read adds nothing"
    );
    let mut moved = connected(SyncState::Synced);
    moved.sync.head = Some("b".repeat(40));
    world.publish(moved);
    read(&mut world, page(vec![new, old], None));
    assert_eq!(world.keys("flash-"), ["flash-0"]);
    click(&mut world, "nav-library");
    click(&mut world, "nav-sync");
    assert!(world.shows("sync-change-new"), "the pages read stay");
    assert!(world.keys("flash-").is_empty());
}

#[test]
fn a_failed_read_says_why_and_waits_for_the_library_to_move() {
    let mut world = sync(connected(SyncState::Synced));
    read(&mut world, Err(AppError::validation("Git is busy.")));
    assert!(world.shows("global-error"));
    world.publish(connected(SyncState::Synced));
    let reading = |world: &World| {
        let window = world.rt.state.window.as_ref();
        window.is_some_and(|window| window.pages.sync.history.reads())
    };
    assert!(!reading(&world));
    let mut moved = connected(SyncState::Synced);
    moved.sync.head = Some("b".repeat(40));
    world.publish(moved);
    assert!(reading(&world));
}
