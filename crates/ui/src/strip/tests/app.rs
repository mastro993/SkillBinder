//! The strip in the app: a change started as the menu or a command starts one, whose return the
//! test decides.

use crate::activity::{Activity, Landing};
use crate::snapshot_query::fixture::{Fixture, HOME};
use crate::state::{Change, Nav, Route};
use crate::strip::block;
use crate::testing::World;
use rune::{CloseResponse, Key, QuitReason};
use skillbinder_proto::{
    ActivationProgress, AppError, AppResult, AppSnapshot, CopyState, ManagedCopy, SkillId,
};
use tokio::sync::oneshot;

type Returns = oneshot::Sender<AppResult<Landing>>;

/// Starts a switch to Review, which returns what the test sends.
fn start(world: &mut World) -> Returns {
    let (returns, returned) = oneshot::channel();
    let work = async move { returned.await.unwrap_or_else(|_| Err(AppError::storage())) };
    let activity = Activity::Switching {
        preset: "Review".into(),
    };
    world
        .rt
        .update(move |s, _| block(s, activity, work, |_, _| {}));
    world.frame();
    returns
}

/// Sends `result` as the change's return, and waits until the strip ends or shows Done.
fn returns(world: &mut World, returns: Returns, result: AppResult<Landing>) {
    let _ = returns.send(result);
    world.until("the change returns", |rt| {
        rt.state.gate.change
            != Some(Change::Running(Activity::Switching {
                preset: "Review".into(),
            }))
    });
}

fn route(world: &World) -> Option<Route> {
    let window = world.rt.state.window.as_ref();
    window.map(|window| window.nav.route().clone())
}

/// A library where one Claude Code copy differs from the library's.
fn waiting() -> AppSnapshot {
    let mut snapshot = Fixture::new().build();
    if let Some(library) = &mut snapshot.library {
        library.copies = vec![ManagedCopy {
            skill: SkillId("pdf".into()),
            directory: format!("{HOME}/.claude/skills"),
            state: CopyState::Conflict,
        }];
    }
    snapshot
}

#[test]
fn a_change_blocks_input_from_the_click_and_shows_the_strip_after_300_ms() {
    let mut world = World::live();
    // Sync, with Library to go back to and Settings to go forward to.
    world.rt.state.navigate(|nav| nav.go(Route::Sync));
    world.rt.state.navigate(|nav| nav.go(Route::Settings));
    world.rt.state.navigate(Nav::back);
    world.frame();
    assert_eq!(route(&world), Some(Route::Sync));
    let sent = start(&mut world);
    assert!(world.shows("activation-strip-layer"));
    assert!(!world.shows("activation-strip"), "no pill before 300 ms");
    world.rt.click("nav-library");
    world.frame();
    assert_eq!(route(&world), Some(Route::Sync), "the click is taken");
    world.rt.state.navigate(Nav::back);
    assert_eq!(route(&world), Some(Route::Sync), "Back does nothing");
    world.rt.state.navigate(Nav::forward);
    assert_eq!(route(&world), Some(Route::Sync), "Forward does nothing");
    world.press(Key::Tab);
    assert!(
        world.focus_within("activation-strip-layer"),
        "focus stays on it"
    );
    world.press(Key::Escape);
    world.pass(0.3);
    assert!(world.shows("activation-strip"));
    let read = |key| world.text_of(key);
    assert_eq!(
        read("activation-strip-label").as_deref(),
        Some("Switching…")
    );
    assert_eq!(read("activation-strip-percent").as_deref(), Some("0%"));
    let elements = world.rt.elements();
    let labels = elements
        .iter()
        .filter(|e| e.text.as_deref() == Some("Switching…"));
    assert_eq!(labels.count(), 1, "the label shows once");
    assert_eq!(
        world
            .rt
            .elements()
            .iter()
            .find(|e| e.key.as_deref() == Some("activation-strip-progress"))
            .and_then(|e| e.label.clone())
            .as_deref(),
        Some("Switching…"),
        "the line carries the label for assistive technology"
    );
    returns(&mut world, sent, Ok(Landing::default()));
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    assert!(!world.shows("activation-strip-layer"));
    assert_eq!(
        world.text_of("toast-message").as_deref(),
        Some("Switched to Review")
    );
}

#[test]
fn quitting_works_while_the_strip_is_up() {
    let mut world = World::live();
    let _sent = start(&mut world);
    world.pass(0.3);
    world.rt.request_quit(QuitReason::User);
    assert_eq!(world.quits(), 1);
}

#[test]
fn a_refused_change_ends_without_a_toast_and_shows_why() {
    let mut world = World::live();
    let sent = start(&mut world);
    world.pass(0.3);
    returns(&mut world, sent, Err(AppError::storage()));
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    assert!(!world.shows("toast-message"));
    assert!(world.shows("global-error"));
    world.rt.click("nav-sync");
    world.frame();
    assert!(!world.shows("global-error"), "a page replaces it");
}

#[test]
fn copies_that_wait_end_it_in_the_done_pill_whose_escape_closes_it() {
    let mut world = World::showing(waiting());
    let sent = start(&mut world);
    returns(&mut world, sent, Ok(Landing::default()));
    world.frame();
    assert_eq!(world.rt.state.gate.change, Some(Change::Showing));
    assert_eq!(
        world.text_of("activation-strip-label").as_deref(),
        Some("Done · 1 needs attention")
    );
    world.press(Key::Tab);
    assert!(world.focus_within("activation-strip-layer"));
    world.press(Key::Escape);
    assert!(!world.shows("activation-strip-layer"));
    assert!(world.rt.state.gate.change.is_none());
    assert!(!world.shows("toast-message"));
}

#[test]
fn the_done_pill_ends_by_itself_once_no_copy_waits_and_the_gate_opens() {
    let mut world = World::showing(Fixture::new().build());
    let sent = start(&mut world);
    // The change leaves a copy waiting, under the strip, so no review has opened.
    world.publish(waiting());
    returns(&mut world, sent, Ok(Landing::default()));
    world.frame();
    assert!(world.shows("activation-strip"), "the pill shows");
    assert!(world.rt.state.gate.blocked(&world.rt.state.snapshot));
    // The copy is resolved outside the pill, as the starting command's replace prompt does.
    world.publish(Fixture::new().build());
    world.until("the pill ends", |rt| rt.state.gate.change.is_none());
    assert!(!world.shows("activation-strip-layer"));
    assert!(!world.rt.state.gate.blocked(&world.rt.state.snapshot));
    assert!(world.leaving("activation-strip"), "the pill fades out");
    assert!(!world.shows("toast-message"), "the pill already reported");
    assert!(!world.shows("copies-review-dialog"), "no review opens");
}

#[test]
fn review_on_the_done_pill_opens_the_review_of_the_copies_that_wait() {
    let mut world = World::showing(waiting());
    let sent = start(&mut world);
    returns(&mut world, sent, Ok(Landing::default()));
    world.frame();
    world.rt.click("activation-strip-review");
    world.frame();
    assert!(!world.shows("activation-strip-layer"));
    assert!(world.shows("copies-review-dialog"));
    assert_eq!(
        world.text_of("copies-review-slug-0").as_deref(),
        Some("pdf")
    );
}

#[test]
fn a_window_opened_while_a_change_runs_shows_its_strip_at_once() {
    let mut world = World::background();
    let sent = start(&mut world);
    assert!(world.rt.state.window.is_none());
    world.rt.update(|s, _| s.open_window());
    world.frame();
    world.frame();
    assert!(world.shows("activation-strip"));
    returns(&mut world, sent, Ok(Landing::default()));
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    assert!(world.shows("toast-message"));
}

#[test]
fn closing_the_window_leaves_a_running_change_to_finish_without_a_strip() {
    let mut world = World::showing(waiting());
    let sent = start(&mut world);
    assert_eq!(world.rt.request_close(), CloseResponse::Close);
    world.frame();
    returns(&mut world, sent, Ok(Landing::default()));
    assert!(
        world.rt.state.gate.change.is_none(),
        "no Done pill without a window"
    );
}

#[test]
fn closing_the_window_under_the_done_pill_ends_the_strip() {
    let mut world = World::showing(waiting());
    let sent = start(&mut world);
    returns(&mut world, sent, Ok(Landing::default()));
    assert_eq!(world.rt.state.gate.change, Some(Change::Showing));
    assert_eq!(world.rt.request_close(), CloseResponse::Close);
    world.frame();
    assert!(world.rt.state.gate.change.is_none());
}

#[cfg(feature = "native-test")]
#[test]
fn a_held_strip_shows_50_percent_and_ends_once_released() {
    let mut world = World::live();
    world.rt.update(|s, _| s.holds.strip = true);
    let sent = start(&mut world);
    returns(&mut world, sent, Ok(Landing::default()));
    world.pass(1.0);
    assert_eq!(
        world.text_of("activation-strip-percent").as_deref(),
        Some("50%")
    );
    world.rt.update(|s, _| s.holds.strip = false);
    world.frame();
    assert!(world.rt.state.gate.change.is_none());
    assert!(world.shows("toast-message"));
}

#[test]
fn the_strip_and_the_toast_leave_with_motion_though_no_input_ends_them() {
    let mut world = World::live();
    let sent = start(&mut world);
    world.pass(0.3);
    returns(&mut world, sent, Ok(Landing::default()));
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    assert!(world.leaving("activation-strip"), "the pill fades out");
    let toasted = |rt: &rune::Runtime<crate::state::State>| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|window| window.toast.is_some())
    };
    world.until("the toast shows", toasted);
    world.until("the toast closes", move |rt| !toasted(rt));
    assert!(world.leaving("toast"), "the toast leaves");
}

#[test]
fn a_new_percent_and_the_landing_move_the_line_with_motion() {
    let mut world = World::showing(Fixture::new().build());
    let sent = start(&mut world);
    world.pass(0.3);
    let mut snapshot = (*world.rt.state.snapshot).clone();
    snapshot.activation = Some(ActivationProgress {
        done: 1,
        total: 2,
        step: None,
    });
    world.publish(snapshot);
    let grows = |world: &World, toward: &str| {
        let elements = world.rt.elements();
        let fill = elements.iter().find(|e| {
            e.key.as_deref() == Some("fill") && e.path.contains("activation-strip-progress")
        });
        let Some(fill) = fill else {
            panic!("the line has no fill");
        };
        assert!(
            fill.rect[2] < fill.target[2],
            "it grows toward {toward}: {fill:?}"
        );
    };
    grows(&world, "50%");
    world.pass(0.3);
    returns(&mut world, sent, Ok(Landing::default()));
    grows(&world, "100%");
}

#[test]
fn a_refusal_while_the_last_toast_shows_stacks_above_it() {
    let mut world = World::live();
    let sent = start(&mut world);
    returns(&mut world, sent, Ok(Landing::default()));
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    let sent = start(&mut world);
    world.pass(0.3);
    returns(&mut world, sent, Err(AppError::storage()));
    world.until("the strip ends", |rt| rt.state.gate.change.is_none());
    world.pass(0.5);
    let elements = world.rt.elements();
    let rect = |key: &str| {
        let shown = elements
            .iter()
            .find(|e| e.key.as_deref() == Some(key) && !e.exiting);
        shown.map(|e| e.rect)
    };
    let (Some(error), Some(toast)) = (rect("global-error"), rect("toast")) else {
        panic!("the error and the toast both show");
    };
    assert!(error[1] + error[3] <= toast[1], "{error:?} above {toast:?}");
}
