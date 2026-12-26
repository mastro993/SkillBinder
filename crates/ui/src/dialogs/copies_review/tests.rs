use super::*;
use crate::snapshot_query::fixture::{Fixture, HOME};
use crate::testing::World;
use rune::Key;
use skillbinder_proto::{CopyState, ManagedCopy, SkillId};

fn copy(directory: &str, slug: &str, state: CopyState) -> ManagedCopy {
    ManagedCopy {
        skill: SkillId(slug.to_owned()),
        directory: directory.to_owned(),
        state,
    }
}

fn item(directory: &str, slug: &str) -> Item {
    (directory.to_owned(), SkillId(slug.to_owned()))
}

#[test]
fn the_review_lists_exactly_the_copies_that_need_attention() {
    let reason = || "No access.".to_owned();
    let copies = [
        copy("/h/.claude/skills", "applied", CopyState::Applied),
        copy("/h/.claude/skills", "skipped", CopyState::Skipped),
        copy("/h/.cursor/skills", "conflict", CopyState::Conflict),
        copy(
            "/h/.claude/skills",
            "edited",
            CopyState::Edited { active: false },
        ),
        copy(
            "/h/.claude/skills",
            "unwritten",
            CopyState::NotApplied(reason()),
        ),
        copy("/h/.claude/skills", "kept", CopyState::NotRemoved(reason())),
    ];
    let review = Review::of(&copies);
    let listed: Vec<_> = review.items.iter().map(|(item, _)| item.clone()).collect();
    // Copies the change writes come before those it removes.
    assert_eq!(
        listed,
        [
            item("/h/.cursor/skills", "conflict"),
            item("/h/.claude/skills", "unwritten"),
            item("/h/.claude/skills", "edited"),
            item("/h/.claude/skills", "kept"),
        ]
    );
    assert_eq!(review.items[0].1, "Different copy there");
    let mut snapshot = Fixture::new().build();
    if let Some(library) = &mut snapshot.library {
        library.copies = copies.to_vec();
    }
    assert_eq!(waiting_copies(&snapshot), 4);
    assert_eq!(attention_label(1), "1 needs attention");
    assert_eq!(attention_label(4), "4 need attention");
}

#[test]
fn each_problem_offers_its_answers_and_settles_with_what_was_done() {
    let conflict = copy("/h/.cursor/skills", "tailwind-helper", CopyState::Conflict);
    let edited = copy(
        "/h/.claude/skills",
        "release-notes",
        CopyState::Edited { active: false },
    );
    let unwritten = copy(
        "/h/.windsurf/skills",
        "pdf-tools",
        CopyState::NotApplied("No access.".to_owned()),
    );
    let mut review = Review::of(&[conflict.clone(), edited.clone(), unwritten.clone()]);
    let rows = |review: &Review, copies: &[ManagedCopy]| -> Vec<Row> {
        review
            .items
            .iter()
            .map(|(item, _)| review.row(item, copies))
            .collect()
    };
    let asked = [conflict.clone(), edited.clone(), unwritten.clone()];
    let choices: Vec<_> = rows(&review, &asked)
        .into_iter()
        .map(|row| match row {
            Row::Ask(choice, _) => (choice.reason, choice.yes, choice.no),
            Row::Settled(word) => panic!("settled early: {word}"),
        })
        .collect();
    assert_eq!(
        choices,
        [
            ("Different copy there", Answer::Replace, Some(Answer::Keep)),
            ("Can't write the folder", Answer::Retry, Some(Answer::Skip)),
            ("You changed it here", Answer::Remove, Some(Answer::Keep)),
        ]
    );

    // Replace landed, Keep removed the edited copy's record, and Skip settles at once.
    review.answers.insert(
        item(&conflict.directory, "tailwind-helper"),
        Answer::Replace,
    );
    review
        .answers
        .insert(item(&edited.directory, "release-notes"), Answer::Keep);
    review
        .answers
        .insert(item(&unwritten.directory, "pdf-tools"), Answer::Skip);
    let now = [
        copy("/h/.cursor/skills", "tailwind-helper", CopyState::Applied),
        unwritten,
    ];
    assert_eq!(
        rows(&review, &now),
        [
            Row::Settled("Replaced"),
            Row::Settled("Skipped"),
            Row::Settled("Kept"),
        ]
    );
}

#[test]
fn a_skills_review_offers_only_replace_for_a_kept_copy_and_settles_one_just_kept() {
    let kept = copy("/h/.cursor/skills", "pdf", CopyState::Skipped);
    let conflict = copy("/h/.claude/skills", "pdf", CopyState::Conflict);
    let skill = SkillId("pdf".to_owned());
    let mut review = Review::of_skill(&[kept.clone(), conflict.clone()], &skill);
    let now = [kept.clone(), conflict.clone()];
    let offered: Vec<_> = review
        .items
        .iter()
        .map(|(item, _)| match review.row(item, &now) {
            Row::Ask(choice, _) => (choice.reason, choice.yes, choice.no),
            Row::Settled(word) => panic!("settled early: {word}"),
        })
        .collect();
    assert_eq!(
        offered,
        [
            ("You kept your copy", Answer::Replace, None),
            ("Different copy there", Answer::Replace, Some(Answer::Keep)),
        ]
    );
    // Keep left the conflicting copy skipped: its row settles instead of asking again.
    review
        .answers
        .insert(item(&conflict.directory, "pdf"), Answer::Keep);
    let after = [kept, copy("/h/.claude/skills", "pdf", CopyState::Skipped)];
    let row = review
        .items
        .iter()
        .find(|((directory, _), _)| directory == &conflict.directory)
        .map(|(item, _)| review.row(item, &after));
    assert_eq!(row, Some(Row::Settled("Kept")));
}

#[test]
fn an_answer_that_did_not_take_asks_again() {
    let conflict = copy("/h/.cursor/skills", "tailwind-helper", CopyState::Conflict);
    let mut review = Review::of(std::slice::from_ref(&conflict));
    review.answers.insert(
        item(&conflict.directory, "tailwind-helper"),
        Answer::Replace,
    );
    assert!(matches!(
        review.row(&review.items[0].0, std::slice::from_ref(&conflict)),
        Row::Ask(..)
    ));
    // A copy settled some other way reads as done.
    let fresh = Review::of(std::slice::from_ref(&conflict));
    assert_eq!(fresh.row(&fresh.items[0].0, &[]), Row::Settled("Done"));
}

/// Cursor's global directory.
fn cursor() -> String {
    format!("{HOME}/.cursor/skills")
}

/// A library whose Cursor copy of tailwind-helper differs and whose pdf-tools copy could not be
/// written, with `tailwind` as the first copy's state.
fn waiting(tailwind: CopyState) -> skillbinder_proto::AppSnapshot {
    let mut snapshot = Fixture::new()
        .agent("cursor", "Cursor", ".cursor/skills", ".cursor/skills", true)
        .build();
    if let Some(library) = &mut snapshot.library {
        library.copies = vec![
            copy(&cursor(), "tailwind-helper", tailwind),
            copy(
                &cursor(),
                "pdf-tools",
                CopyState::NotApplied("No access.".into()),
            ),
        ];
    }
    snapshot
}

fn opened(snapshot: skillbinder_proto::AppSnapshot) -> World {
    let mut world = World::showing(snapshot);
    world.rt.update(|s, _| open(s));
    world.frame();
    world
}

#[test]
fn the_review_names_each_copy_its_place_and_reason_and_takes_focus() {
    let mut world = opened(waiting(CopyState::Conflict));
    let titled = world.rt.elements().into_iter().any(|element| {
        element.role == "dialog" && element.label.as_deref() == Some("2 need attention")
    });
    assert!(titled);
    let read = |world: &World, key: &str| world.text_of(key);
    assert_eq!(
        read(&world, "copies-review-slug-0").as_deref(),
        Some("tailwind-helper")
    );
    assert_eq!(
        read(&world, "copies-review-place-0").as_deref(),
        Some("→ Cursor")
    );
    assert_eq!(
        read(&world, "copies-review-reason-0").as_deref(),
        Some("Different copy there")
    );
    assert_eq!(
        read(&world, "copies-review-reason-1").as_deref(),
        Some("Can't write the folder")
    );
    assert!(world.shows("copies-review-yes-0") && world.shows("copies-review-no-1"));
    assert!(
        world.focus_within("copies-review-dialog"),
        "the review takes focus"
    );
    world.press(Key::Tab);
    assert!(
        world.focus_within("copies-review-dialog"),
        "Tab stays inside it"
    );
}

#[test]
fn skip_settles_its_row_and_done_or_escape_closes_the_review() {
    let mut world = opened(waiting(CopyState::Conflict));
    world.rt.click("copies-review-no-1");
    world.frame();
    assert_eq!(
        world.text_of("copies-review-settled-1").as_deref(),
        Some("Skipped")
    );
    // A settled row keeps the reason it was listed for.
    assert_eq!(
        world.text_of("copies-review-reason-1").as_deref(),
        Some("Can't write the folder")
    );
    world.rt.click("copies-review-done");
    world.frame();
    assert!(!world.shows("copies-review-done"));
    world.rt.update(|s, _| open(s));
    world.frame();
    assert!(world.shows("copies-review-done"));
    world.press(Key::Escape);
    assert!(!world.shows("copies-review-done"));
}

#[test]
fn an_answer_runs_as_short_work_and_its_row_settles_once_the_copy_no_longer_waits() {
    let mut world = opened(waiting(CopyState::Conflict));
    world.rt.click("copies-review-yes-0");
    world.frame();
    world.until("the answer returns", |rt| rt.state.gate.attempt.is_none());
    // The copy still differs here, so the row asks again.
    assert!(world.shows("copies-review-yes-0"));
    world.publish(waiting(CopyState::Applied));
    assert_eq!(
        world.text_of("copies-review-settled-0").as_deref(),
        Some("Replaced")
    );
}

#[test]
fn an_answer_that_failed_shows_why_until_the_next_answer() {
    let mut world = opened(waiting(CopyState::Conflict));
    // The engine has no such copy, so Replace fails.
    world.rt.click("copies-review-yes-0");
    world.frame();
    world.until("the answer returns", |rt| rt.state.gate.attempt.is_none());
    assert!(world.shows("global-error"));
    world.rt.click("copies-review-no-1");
    world.frame();
    assert!(!world.shows("global-error"), "Skip clears it");
    world.rt.click("copies-review-yes-0");
    world.frame();
    world.until("the answer returns", |rt| rt.state.gate.attempt.is_none());
    assert!(world.shows("global-error"));
    world.rt.click("copies-review-no-0");
    world.frame();
    assert!(!world.shows("global-error"), "Keep clears it");
}

#[test]
fn a_list_taller_than_the_window_scrolls_to_every_answer() {
    let mut snapshot = waiting(CopyState::Conflict);
    if let Some(library) = &mut snapshot.library {
        library.copies = (0..14)
            .map(|n| copy(&cursor(), &format!("skill-{n}"), CopyState::Conflict))
            .collect();
    }
    let mut world = opened(snapshot);
    let last = "copies-review-yes-13";
    for _ in 0..64 {
        let elements = world.rt.elements();
        if elements
            .iter()
            .any(|e| e.focused && e.key.as_deref() == Some(last))
        {
            break;
        }
        world.press(Key::Tab);
    }
    let elements = world.rt.elements();
    let rect = |key: &str| {
        let keyed = elements.iter().find(|e| e.key.as_deref() == Some(key));
        keyed.map(|e| e.rect)
    };
    let (Some(button), Some(panel)) = (rect(last), rect("copies-review-dialog")) else {
        panic!("the last answer or the dialog is missing");
    };
    assert!(button[1] >= panel[1], "{button:?} in {panel:?}");
    assert!(
        button[1] + button[3] <= panel[1] + panel[3],
        "the last answer scrolls into the dialog: {button:?} in {panel:?}"
    );
}

#[test]
fn the_review_waits_for_short_work_which_may_ask_about_the_copies_itself() {
    let mut world = World::showing(Fixture::new().build());
    let running = world.rt.state.attempts.next();
    world.rt.state.gate.attempt = Some(running);
    world.publish(waiting(CopyState::Conflict));
    assert!(!world.shows("copies-review-dialog"));
    world.rt.state.gate.attempt = None;
    world.frame();
    assert!(world.shows("copies-review-dialog"));
}

#[test]
fn with_no_copy_waiting_the_review_opens_nothing() {
    let world = opened(Fixture::new().build());
    assert!(!world.shows("copies-review-done"));
}
