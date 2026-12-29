use super::{TrayAction, TrayItem, TrayMenu};
use crate::activity::Activity;
use crate::dialogs::copies_review::waiting_copies;
use crate::snapshot_query::fixture::{Fixture, id, preset_id};
use crate::state::{Change, Gate};
use rune::machine::Seq;
use skillbinder_proto::{
    ActivationProgress, AppSnapshot, AppUpdateState, AppVersion, CannotInstall, CopyState,
    ManagedCopy, SyncAction, UpdateCheck, UpdateOutcome,
};

mod app_update;

/// Default, Review, and Writing, in sidebar order, with Review active, and Git found.
fn snapshot() -> AppSnapshot {
    let mut snapshot = Fixture::new()
        .preset("review", "Review")
        .preset("writing", "Writing")
        .active("review")
        .build();
    snapshot.bootstrap.git_version = Some("2.50.0".into());
    snapshot
}

/// A switch to Review that has not returned yet.
fn switching() -> Gate {
    Gate {
        change: Some(Change::Running(Activity::Switching {
            preset: "Review".into(),
        })),
        ..Gate::default()
    }
}

/// The window's short work: a dialog's operation still running.
fn busy() -> Gate {
    Gate {
        attempt: Some(Seq::new().next()),
        ..Gate::default()
    }
}

/// The id Rune's tray gets for `item`: an action's, or a label's, which is never picked.
fn item_id(item: &TrayItem) -> String {
    match item {
        TrayItem::Action { action, .. } => action.id(),
        TrayItem::Label { id, .. } => (*id).into(),
        TrayItem::Separator => "separator".into(),
    }
}

/// Each row as text: `[x]`, `[ ]`, or nothing for its check, then its label, `(off)` when
/// disabled, and `---` for a separator.
fn rows(menu: &TrayMenu) -> Vec<String> {
    menu.items
        .iter()
        .map(|item| match item {
            TrayItem::Action {
                label,
                enabled,
                checked,
                ..
            } => {
                let check = match checked {
                    Some(true) => "[x] ",
                    Some(false) => "[ ] ",
                    None => "",
                };
                let off = if *enabled { "" } else { " (off)" };
                format!("{check}{label}{off}")
            }
            TrayItem::Label { label, .. } => format!("# {label}"),
            TrayItem::Separator => "---".into(),
        })
        .collect()
}

/// The row whose item has `id`, as [`rows`] shows it.
fn row(menu: &TrayMenu, id: &str) -> Option<String> {
    let position = menu.items.iter().position(|item| item_id(item) == id)?;
    rows(menu).into_iter().nth(position)
}

/// The presets' header, as [`rows`] shows it.
fn header(menu: &TrayMenu) -> Option<String> {
    row(menu, "presets")
}

/// The presets' rows, as [`rows`] shows them.
fn preset_rows(menu: &TrayMenu) -> Vec<String> {
    let presets = menu.items.iter().map(|item| {
        matches!(
            item,
            TrayItem::Action {
                action: TrayAction::ActivatePreset(_),
                ..
            }
        )
    });
    rows(menu)
        .into_iter()
        .zip(presets)
        .filter_map(|(row, preset)| preset.then_some(row))
        .collect()
}

fn copy(skill: &str, state: CopyState) -> ManagedCopy {
    ManagedCopy {
        skill: id(skill),
        directory: "/home/.claude/skills".into(),
        state,
    }
}

fn with_copies(copies: Vec<ManagedCopy>) -> AppSnapshot {
    let mut snapshot = snapshot();
    if let Some(library) = snapshot.library.as_mut() {
        library.copies = copies;
    }
    snapshot
}

#[test]
fn presets_show_in_sidebar_order_with_only_the_active_one_checked() {
    let menu = TrayMenu::new(&snapshot(), &Gate::default());
    assert_eq!(
        rows(&menu),
        [
            "# Skills are up to date",
            "---",
            "# Presets",
            "[ ] Default",
            "[x] Review",
            "[ ] Writing",
            "---",
            "# App updates are off in this build",
            "Open SkillBinder",
            "---",
            "Quit SkillBinder",
        ]
    );
    assert!(matches!(
        menu.items.last(),
        Some(TrayItem::Action {
            action: TrayAction::Quit,
            shortcut: Some('Q'),
            ..
        })
    ));
}

#[test]
fn before_onboarding_finishes_only_open_and_quit_show() {
    let mut snapshot = with_copies(vec![copy("review", CopyState::Conflict)]);
    snapshot.bootstrap.onboarding.finished = false;
    let menu = TrayMenu::new(&snapshot, &Gate::default());
    assert_eq!(rows(&menu), ["Open SkillBinder", "---", "Quit SkillBinder"]);
}

#[test]
fn a_running_switch_shows_its_progress_and_disables_every_preset() {
    let mut snapshot = snapshot();
    snapshot.activation = Some(ActivationProgress {
        done: 2,
        total: 5,
        step: None,
    });
    let menu = TrayMenu::new(&snapshot, &switching());
    assert_eq!(header(&menu).as_deref(), Some("# Switching to Review… 40%"));
    assert_eq!(
        preset_rows(&menu),
        ["[ ] Default (off)", "[x] Review (off)", "[ ] Writing (off)"]
    );
    snapshot.activation = None;
    let menu = TrayMenu::new(&snapshot, &switching());
    assert_eq!(header(&menu).as_deref(), Some("# Switching to Review…"));
}

#[test]
fn presets_stay_disabled_while_a_change_short_work_a_command_or_update_all_runs() {
    let mut snapshot = snapshot();
    let disabled = |snapshot: &AppSnapshot, gate: &Gate| {
        preset_rows(&TrayMenu::new(snapshot, gate))
            .iter()
            .all(|row| row.ends_with("(off)"))
    };
    assert!(disabled(&snapshot, &switching()));
    assert!(disabled(&snapshot, &busy()));
    let mut command = Gate::default();
    command.command_change(true);
    assert!(disabled(&snapshot, &command));
    assert!(!disabled(&snapshot, &Gate::default()));
    // Only a running change replaces the header.
    assert_eq!(
        header(&TrayMenu::new(&snapshot, &busy())).as_deref(),
        Some("# Presets")
    );
    // Update all blocks them however it started, the window open or not.
    snapshot.updating = Some((1, 3));
    assert!(disabled(&snapshot, &Gate::default()));
}

#[test]
fn the_attention_item_counts_the_copies_the_strip_counts() {
    let waiting = with_copies(vec![
        copy("review", CopyState::Conflict),
        copy("write", CopyState::Edited { active: false }),
        copy("lint", CopyState::Applied),
        copy("old", CopyState::Skipped),
    ]);
    assert_eq!(waiting_copies(&waiting), 2);
    let menu = TrayMenu::new(&waiting, &Gate::default());
    assert_eq!(
        rows(&menu)[..2],
        ["⚠ 2 skill copies need attention…", "---"]
    );
    assert!(matches!(
        &menu.items[0],
        TrayItem::Action {
            action: TrayAction::ReviewCopies,
            ..
        }
    ));
    let one = with_copies(vec![copy("review", CopyState::Conflict)]);
    let menu = TrayMenu::new(&one, &Gate::default());
    assert_eq!(rows(&menu)[0], "⚠ 1 skill copy needs attention…");
}

#[test]
fn every_action_is_found_by_its_id() {
    for action in [
        TrayAction::ReviewCopies,
        TrayAction::UpdateAll,
        TrayAction::LibraryUpdates,
        TrayAction::ActivatePreset(preset_id("review")),
        TrayAction::CheckAppUpdate,
        TrayAction::Restart,
        TrayAction::DownloadAppUpdate,
        TrayAction::OpenWindow,
        TrayAction::Quit,
    ] {
        assert_eq!(TrayAction::from_id(&action.id()), Some(action));
    }
    assert_eq!(TrayAction::from_id("presets"), None);
}

/// `snapshot` with an update found for each of `slugs`.
fn with_updates(slugs: &[&str]) -> AppSnapshot {
    let mut snapshot = snapshot();
    let found = slugs
        .iter()
        .fold(Fixture::new(), |fixture, slug| {
            fixture.update(slug, UpdateCheck::Available)
        })
        .build();
    snapshot.updates = found.updates;
    snapshot
}

/// The skill update group's rows: everything above the presets' header.
fn update_rows(snapshot: &AppSnapshot, gate: &Gate) -> Vec<String> {
    let menu = TrayMenu::new(snapshot, gate);
    rows(&menu)
        .into_iter()
        .take_while(|row| row != "---")
        .collect()
}

#[test]
fn the_skill_update_status_is_the_first_that_applies() {
    let idle = Gate::default();
    let outcome = |failed: usize| UpdateOutcome {
        updated: vec![id("lint")],
        failed: (0..failed)
            .map(|index| id(&format!("skill-{index}")))
            .collect(),
    };
    let mut snapshot = with_updates(&["lint", "review"]);
    snapshot.checking = true;
    snapshot.updating = Some((1, 2));
    snapshot.update_all_outcome = Some(outcome(1));
    snapshot.bootstrap.git_version = None;
    assert_eq!(update_rows(&snapshot, &idle), ["# Skill updates need Git"]);
    snapshot.bootstrap.git_version = Some("2.50.0".into());
    assert_eq!(update_rows(&snapshot, &idle), ["# Updating 1 of 2 skills…"]);
    snapshot.updating = None;
    assert_eq!(update_rows(&snapshot, &idle), ["Updated 1 · 1 failed"]);
    let menu = TrayMenu::new(&snapshot, &idle);
    assert!(matches!(
        &menu.items[0],
        TrayItem::Action {
            action: TrayAction::LibraryUpdates,
            enabled: true,
            ..
        }
    ));
    // An outcome with no failure leaves nothing to look at.
    snapshot.update_all_outcome = Some(outcome(0));
    assert_eq!(
        update_rows(&snapshot, &idle),
        ["# 2 skills have updates", "Update all"]
    );
    let mut one = with_updates(&["review"]);
    assert_eq!(
        update_rows(&one, &idle),
        ["# 1 skill has an update", "Update all"]
    );
    one.updates.clear();
    one.checking = true;
    assert_eq!(update_rows(&one, &idle), ["# Checking skill updates…"]);
    one.checking = false;
    assert_eq!(update_rows(&one, &idle), ["# Skills are up to date"]);
}

#[test]
fn update_all_is_disabled_while_a_change_short_work_or_git_runs() {
    let mut snapshot = with_updates(&["review"]);
    let enabled = |snapshot: &AppSnapshot, gate: &Gate| {
        update_rows(snapshot, gate).last().map(String::as_str) == Some("Update all")
    };
    assert!(enabled(&snapshot, &Gate::default()));
    assert!(!enabled(&snapshot, &switching()));
    assert!(!enabled(&snapshot, &busy()));
    for action in [SyncAction::Sync, SyncAction::Push] {
        snapshot.syncing = Some(action);
        assert!(!enabled(&snapshot, &Gate::default()));
    }
}

#[test]
fn the_dot_shows_while_skills_have_updates_copies_wait_or_an_app_update_waits() {
    let dot = |snapshot: &AppSnapshot| TrayMenu::new(snapshot, &Gate::default()).dot;
    let mut quiet = snapshot();
    assert!(!dot(&quiet));
    assert!(dot(&with_updates(&["review"])));
    assert!(dot(&with_copies(vec![copy("review", CopyState::Conflict)])));
    let version = AppVersion {
        major: 0,
        minor: 2,
        patch: 0,
        beta: None,
    };
    let notes_url = String::from("https://example.invalid/notes");
    for (state, shown) in [
        (
            AppUpdateState::Ready {
                version,
                notes_url: notes_url.clone(),
            },
            true,
        ),
        (
            AppUpdateState::DownloadOnly {
                version,
                notes_url,
                reason: CannotInstall::OutsideApplications,
            },
            true,
        ),
        (
            AppUpdateState::Downloading {
                version,
                percent: Some(40),
            },
            false,
        ),
        (AppUpdateState::Checking, false),
        (AppUpdateState::Idle { last_failure: None }, false),
    ] {
        quiet.app_update.state = state;
        assert_eq!(dot(&quiet), shown, "{:?}", quiet.app_update.state);
    }
}

#[test]
fn rune_draws_presets_as_checks_and_labels_as_items_no_one_picks() {
    let snapshot = Fixture::new()
        .preset("docs", "Docs & Specs")
        .preset("snake", "snake_case")
        .active("docs")
        .build();
    let drawn = TrayMenu::new(&snapshot, &Gate::default()).drawn();
    // Names go as typed: Rune keeps `&` and `_` from turning into mnemonics itself.
    for item in [
        rune::TrayItem::action("presets", "Presets").enabled(false),
        rune::TrayItem::check("preset:docs", "Docs & Specs", true),
        rune::TrayItem::check("preset:snake", "snake_case", false),
        rune::TrayItem::Separator,
    ] {
        assert!(drawn.contains(&item), "{item:?} in {drawn:?}");
    }
    let quit = "mod+q".parse().ok().map(|shortcut| {
        rune::TrayItem::action("quit", "Quit SkillBinder").key_equivalent(shortcut)
    });
    assert_eq!(drawn.last(), quit.as_ref());
}
