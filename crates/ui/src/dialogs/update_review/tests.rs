//! The update review headless (ADR 0046, layer 1). `crates/ui` writes no Git source, so a fixture
//! review lands through the dialog's own landings; the engine's real answers are used where an
//! empty library gives them.

use super::{Failure, Landing, Phase, UpdateReview, changes, fetched, landed};
use crate::dialogs::DialogState;
use crate::snapshot_query::fixture::{Fixture, id};
use crate::state::{Route, State};
use crate::testing::World;
use rune::Key;
use rune::machine::Attempt;
use skillbinder_proto::{
    AppError, AppSnapshot, FileChange, Moved, ReviewedFile, Shown, SkillSource, SyncAction,
    UpdateCheck, UpdateOutcome, UpdateReview as Review,
};

const PATCH: &str = "\
diff --git a/SKILL.md b/SKILL.md
--- a/SKILL.md
+++ b/SKILL.md
@@ -1,2 +1,3 @@
 # PDF
-Read a page I edited.
+Read a page.
+Fill a form.
diff --git a/form.pdf b/form.pdf
Binary files a/form.pdf and b/form.pdf differ
diff --git a/notes.md b/notes.md
deleted file mode 100644
--- a/notes.md
+++ /dev/null
@@ -1 +0,0 @@
-Old notes.
diff --git a/table.csv b/table.csv
new file mode 100644
diff --git a/words.txt b/words.txt
";

/// pdf and sql, each with an update, and Git.
fn library() -> AppSnapshot {
    let mut snapshot = Fixture::new()
        .skill("pdf", "Read PDFs.", None)
        .update("pdf", UpdateCheck::Available)
        .skill("sql", "Write SQL.", None)
        .update("sql", UpdateCheck::Available)
        .build();
    snapshot.bootstrap.git_version = Some("2.47.0".into());
    snapshot
}

/// What updating pdf changes: a file of each kind a review shows.
fn review() -> Review {
    let file = |path: &str, change, (additions, deletions), shown| ReviewedFile {
        path: path.to_owned(),
        change,
        additions,
        deletions,
        shown,
    };
    let binary = Shown::Binary {
        before: None,
        after: None,
    };
    Review {
        id: id("pdf"),
        source: SkillSource {
            url: "https://github.com/acme/skills".to_owned(),
            reference: None,
            path: "skills/pdf".to_owned(),
        },
        from: "from".to_owned(),
        to: "to".to_owned(),
        drifted: false,
        files: vec![
            file("SKILL.md", FileChange::Changed, (2, 1), Shown::Lines),
            file("form.pdf", FileChange::Changed, (0, 0), binary),
            file("notes.md", FileChange::Removed, (0, 1), Shown::Lines),
            file("table.csv", FileChange::Added, (0, 0), Shown::TooLarge),
            file("words.txt", FileChange::Changed, (0, 0), Shown::PastCap),
        ],
        patch: PATCH.to_owned(),
    }
}

/// pdf's page after its Update was pressed, its source still being fetched.
fn fetching(snapshot: AppSnapshot) -> World {
    let mut world = World::showing(snapshot);
    world
        .rt
        .update(|s, _| s.navigate(|nav| nav.go(Route::Skill(id("pdf")))));
    world.frame();
    world.rt.click("update-page-pdf");
    world.frame();
    world
}

/// The review with `review`'s changes shown.
fn reviewing(review: Review) -> World {
    let mut world = fetching(library());
    fetch_brings(&mut world, changes(review, None));
    world
}

fn dialog(s: &State) -> Option<&UpdateReview> {
    match &s.window.as_ref()?.dialog {
        DialogState::UpdateReview(dialog) => Some(dialog),
        _ => None,
    }
}

/// What the dialog waits for: its fetch or its Update.
fn pending(s: &State) -> Option<Attempt> {
    match &dialog(s)?.phase {
        Phase::Fetching(attempt) => Some(*attempt),
        Phase::Ready { updating, .. } => *updating,
        Phase::Failed(_) => None,
    }
}

fn fetch_brings(world: &mut World, changes: Result<super::Changes, Failure>) {
    world.rt.update(move |s, tx| {
        let attempt = pending(s).unwrap_or_else(|| panic!("no fetch runs"));
        fetched(s, attempt, changes, tx);
    });
    world.pass(0.5);
}

fn update_brings(world: &mut World, landing: Landing) {
    world.rt.update(move |s, tx| {
        let attempt = pending(s).unwrap_or_else(|| panic!("no update runs"));
        landed(s, attempt, landing, tx);
    });
    world.pass(0.5);
}

fn press_update(world: &mut World) {
    world.rt.click("update-review-update");
    world.frame();
}

fn failure(retry: bool) -> Failure {
    Failure {
        message: "It is blocked.".to_owned(),
        retry,
    }
}

/// What the elements in `role` read, in order.
fn read(world: &World, role: &str) -> Vec<String> {
    let elements = world.rt.elements().into_iter();
    let of_role = elements.filter(|e| e.role == role && !e.exiting);
    of_role.filter_map(|e| e.accessible_name).collect()
}

/// The changed lines the diff shows, such as `added line 3: Fill a form.`, in order.
fn changed_lines(world: &World) -> Vec<String> {
    let lines = read(world, "listitem").into_iter();
    lines
        .filter(|line| line.starts_with("added") || line.starts_with("removed"))
        .collect()
}

/// pdf's review once its source reads `line` where [`review`]'s adds "Fill a form."
fn adding(line: &str) -> Review {
    let mut review = review();
    review.patch = PATCH.replace("Fill a form.", line);
    review
}

fn shows_line(world: &World, start: &str) -> bool {
    let lines = read(world, "text");
    lines.iter().any(|line| line.starts_with(start))
}

#[test]
fn update_opens_the_review_fetching_and_the_engines_refusal_shows() {
    let mut world = fetching(library());
    assert!(read(&world, "dialog").contains(&"Update pdf".to_owned()));
    assert!(world.shows("update-review-fetching"));
    assert!(shows_line(&world, "Fetching pdf from its source…"));
    assert!(world.disabled("update-review-update"));
    // The engine's own library holds no pdf, so its answer is a refusal.
    world.until("the refusal shows", |rt| {
        dialog(&rt.state).is_some_and(|d| matches!(d.phase, Phase::Failed(_)))
    });
    assert!(shows_line(&world, "Couldn't fetch pdf's source: "));
}

#[test]
fn the_review_lists_each_file_with_its_mark_figures_and_lines_or_why_it_has_none() {
    let world = reviewing(review());
    assert_eq!(
        read(&world, "heading")[1..],
        [
            "SKILL.md, 2 added, 1 removed",
            "form.pdf, 0 added, 0 removed",
            "notes.md, 0 added, 1 removed",
            "table.csv, 0 added, 0 removed",
            "words.txt, 0 added, 0 removed",
        ]
    );
    let lines = read(&world, "text");
    let marks = ["Added", "Changed", "Removed"];
    let marks: Vec<_> = lines
        .iter()
        .filter(|l| marks.contains(&l.as_str()))
        .collect();
    assert_eq!(marks, ["Changed", "Changed", "Removed", "Added", "Changed"]);
    for shown in [
        "github.com/acme/skills · skills/pdf",
        "· 5 files changed ·",
        "+2",
        "−2",
        "Binary file changed",
        "Too large to show (over 128 KiB)",
        "Not shown: this update's changes are too large to show in full.",
    ] {
        assert!(lines.iter().any(|line| line == shown), "{shown}: {lines:?}");
    }
    assert!(!world.shows("update-review-drifted"));
    assert!(!world.shows("update-review-moved"));
    assert!(!world.disabled("update-review-update"));
}

#[test]
fn local_edits_warn_above_the_files_and_show_as_removed_lines() {
    let mut drifted = review();
    drifted.drifted = true;
    let world = reviewing(drifted);
    assert!(shows_line(&world, "pdf was changed outside SkillBinder."));
    let top = |key: &str| {
        let elements = world.rt.elements();
        let shown = elements.iter().find(|e| e.key.as_deref() == Some(key));
        shown.map_or(f32::NAN, |element| element.rect[1])
    };
    assert!(top("update-review-drifted") < top("update-review-files"));
    assert!(
        world.rt.elements().iter().any(|e| {
            let text = e.accessible_name.as_deref().or(e.text.as_deref());
            text.is_some_and(|text| text.contains("Read a page I edited."))
        }),
        "the edited line shows"
    );
}

#[test]
fn a_refusal_shows_without_retry_and_a_failed_fetch_offers_it() {
    let mut world = fetching(library());
    fetch_brings(&mut world, Err(failure(false)));
    assert!(shows_line(&world, "It is blocked."));
    assert!(world.disabled("update-review-update"));
    assert!(!world.shows("update-review-retry"));

    let mut world = fetching(library());
    fetch_brings(&mut world, Err(failure(true)));
    world.rt.click("update-review-retry");
    world.frame();
    assert!(world.shows("update-review-fetching"));
    fetch_brings(&mut world, changes(review(), None));
    assert!(!world.disabled("update-review-update"));
}

#[test]
fn a_patch_that_lacks_a_listed_file_is_not_offered() {
    let mut torn = review();
    torn.files.remove(1);
    let world = reviewing(torn);
    assert!(shows_line(&world, "These changes could not be shown."));
    assert!(world.disabled("update-review-update"));
    assert!(!world.shows("update-review-retry"));
}

#[test]
fn cancel_escape_the_backdrop_and_close_each_leave_without_updating() {
    let ways: [fn(&mut World); 4] = [
        |world| world.rt.click("update-review-cancel"),
        |world| world.press(Key::Escape),
        |world| {
            world.rt.pointer_move(4.0, 400.0);
            world.rt.pointer_down(4.0, 400.0);
            world.rt.pointer_up(4.0, 400.0);
        },
        |world| world.rt.click("close"),
    ];
    for (way, leave) in ways.into_iter().enumerate() {
        let mut world = reviewing(review());
        leave(&mut world);
        world.pass(0.5);
        assert!(!world.shows("update-review-dialog"), "way {way} closes it");
        assert!(world.rt.state.gate.attempt.is_none(), "way {way} updates");
        assert!(world.focus_within("update-page-pdf"), "way {way}'s focus");
    }
}

#[test]
fn a_fetch_that_lands_after_its_dialog_closed_shows_nothing() {
    let mut world = fetching(library());
    let first = pending(&world.rt.state).unwrap_or_else(|| panic!("no fetch runs"));
    world.press(Key::Escape);
    world.pass(0.5);
    world
        .rt
        .update(move |s, tx| fetched(s, first, changes(review(), None), tx));
    world.frame();
    assert!(!world.shows("update-review-dialog"));

    world.rt.click("update-page-pdf");
    world.frame();
    world
        .rt
        .update(move |s, tx| fetched(s, first, changes(review(), None), tx));
    world.frame();
    assert!(world.shows("update-review-fetching"), "a newer fetch runs");
}

#[test]
fn enter_never_updates() {
    let mut world = reviewing(review());
    world.press(Key::Enter);
    assert!(world.rt.state.gate.attempt.is_none());
}

#[test]
fn update_holds_the_dialog_until_it_lands_and_the_page_says_how_it_went() {
    let mut world = reviewing(review());
    world.rt.update(|s, _| {
        if let Some(window) = &mut s.window {
            window.error = Some(AppError::stale("An earlier refusal."));
        }
    });
    press_update(&mut world);
    assert!(world.shows_text("Updating…"));
    assert!(world.shows("update-review-updating"), "its spinner shows");
    let error = world.rt.state.window.as_ref().and_then(|w| w.error.clone());
    assert!(error.is_none(), "new work clears the last refusal");
    assert!(world.disabled("update-review-update"));
    assert!(world.disabled("update-review-cancel"));
    world.press(Key::Escape);
    world
        .rt
        .update(|s, _| s.navigate(|nav| nav.go(Route::Library)));
    world.pass(0.5);
    assert!(
        world.shows("update-review-dialog"),
        "only its landing ends it"
    );

    let outcome = UpdateOutcome {
        updated: vec![id("pdf")],
        failed: Vec::new(),
    };
    update_brings(&mut world, Landing::Updated(outcome));
    assert!(!world.shows("update-review-dialog"));
    assert_eq!(
        world.text_of("skill-update-outcome").as_deref(),
        Some("Updated 1 · 0 failed")
    );
    assert!(world.rt.state.gate.attempt.is_none(), "the gate opens");
}

#[test]
fn changes_that_moved_replace_the_reviewed_ones_and_ask_again() {
    let mut world = reviewing(review());
    let moves = [
        (Moved::Source, "pdf's source changed while you were"),
        (Moved::Library, "pdf changed in your library while"),
    ];
    for (moved, note) in moves {
        press_update(&mut world);
        let line = format!("{moved:?} moved.");
        let now = changes(adding(&line), Some(moved));
        update_brings(&mut world, Landing::Shows(Box::new(now)));
        assert!(shows_line(&world, note));
        assert_eq!(changed_lines(&world)[2], format!("added line 3: {line}"));
        assert!(shows_line(&world, &line), "the line's text is drawn");
        assert!(!world.disabled("update-review-update"));
    }
}

#[test]
fn a_second_review_shows_its_own_lines() {
    let mut world = reviewing(review());
    assert!(shows_line(&world, "Fill a form."));
    world.press(Key::Escape);
    world.frame();
    world.rt.click("update-page-pdf");
    world.frame();
    fetch_brings(&mut world, changes(adding("Sign a form."), None));
    assert!(shows_line(&world, "Sign a form."));
    assert!(!shows_line(&world, "Fill a form."));
}

#[test]
fn a_refused_update_shows_as_itself_without_retry() {
    let mut world = reviewing(review());
    press_update(&mut world);
    let refused = Landing::Shows(Box::new(Err(failure(false))));
    update_brings(&mut world, refused);
    assert!(shows_line(&world, "It is blocked."));
    assert!(!world.shows("update-review-retry"));
    assert!(world.rt.state.gate.attempt.is_none(), "the gate opens");
}

#[test]
fn update_waits_for_other_work_and_a_git_operation() {
    let mut world = reviewing(review());
    let mut syncing = library();
    syncing.syncing = Some(SyncAction::Pull);
    world.publish(syncing);
    assert!(world.disabled("update-review-update"));
    world.publish(library());
    assert!(!world.disabled("update-review-update"));
}
