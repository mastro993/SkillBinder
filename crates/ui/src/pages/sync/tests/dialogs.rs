//! What the page asks before it writes, over an engine with no Git, which refuses every change.

use super::*;

/// The dialog's operation returned.
fn returned(world: &mut World) {
    world.until("the engine answers", |rt| rt.state.gate.attempt.is_none());
}

#[test]
fn discard_asks_first_and_stays_open_when_it_is_refused() {
    let mut world = sync(to_push());
    click(&mut world, "sync-discard-pdf");
    assert!(world.shows_text("Discard your change to pdf?"));
    assert_eq!(
        text(&world, "sync-dialog-body").as_deref(),
        Some("pdf goes back to its last synced version. Your agents' copies follow.")
    );
    click(&mut world, "sync-dialog-confirm");
    assert!(world.disabled("sync-dialog-confirm") && world.disabled("sync-dialog-cancel"));
    world.press(rune::Key::Escape);
    assert!(world.shows("sync-dialog-confirm"), "it holds while it runs");
    returned(&mut world);
    assert!(world.shows("sync-dialog-confirm") && world.shows("global-error"));
    assert!(!world.shows("toast-message"));
    click(&mut world, "sync-dialog-cancel");
    assert!(!world.shows("sync-dialog-confirm"));
    assert!(world.focus_within("sync-discard-pdf"));
}

#[test]
fn a_question_whose_change_is_gone_closes() {
    let mut world = sync(to_push());
    click(&mut world, "sync-discard-pdf");
    let mut pushed = to_push();
    pushed.sync.local.retain(|skill| skill.slug != "pdf");
    world.publish(pushed);
    assert!(!world.shows("sync-dialog-confirm"));
}

#[test]
fn discard_closes_once_it_would_do_something_else() {
    let mut world = sync(to_push());
    click(&mut world, "sync-discard-pdf");
    assert!(world.shows("sync-dialog-confirm"));
    // On a branch with no commits every skill reads as added, so Discard would remove it.
    let mut emptied = to_push();
    for skill in &mut emptied.sync.local {
        skill.kind = ChangeKind::Added;
    }
    world.publish(emptied);
    assert!(!world.shows("sync-dialog-confirm"));
    click(&mut world, "sync-discard-pdf");
    let body = text(&world, "sync-dialog-body").unwrap_or_default();
    assert!(body.contains("Discarding removes it from the library."));
}

#[test]
fn the_menus_dialogs_open_on_what_they_change() {
    let mut world = sync(connected(SyncState::Synced));
    choose(&mut world, "sync-change-branch");
    world.frame();
    assert!(world.shows_text("Change branch"));
    assert!(labeled(&world, "sync-dialog-field", "Branch"));
    assert!(world.focus_within("sync-dialog-field"));
    world.press(rune::Key::Escape);
    assert!(!world.shows("sync-dialog-field"));
    assert!(world.focus_within("sync-more"));

    choose(&mut world, "sync-rename-device");
    world.frame();
    assert!(world.shows_text("Rename this device") && world.shows_text(DEVICE));
    click(&mut world, "sync-dialog-cancel");

    choose(&mut world, "sync-disconnect");
    assert!(world.shows_text("Disconnect from github.com/ada/skills?"));
    let body = text(&world, "sync-dialog-body").unwrap_or_default();
    assert!(body.starts_with("This device stops syncing."));
}

#[test]
fn a_restores_toast_offers_undo_which_discards_it_once_nothing_blocks() {
    let mut world = sync(to_push());
    let restored = || skillbinder_proto::SkillId("pdf".to_owned());
    world.rt.update(move |s, _| {
        if let Some(window) = &mut s.window {
            let message = "Restored pdf · push to share it".to_owned();
            crate::toasts::offer_discard(window, message, restored());
        }
    });
    world.frame();
    let undo = |world: &mut World| {
        let elements = world.rt.elements();
        let button = elements
            .iter()
            .find(|e| e.role == "button" && e.accessible_name.as_deref() == Some("Undo"));
        let rect = button.unwrap_or_else(|| panic!("no Undo")).rect;
        let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
        world.rt.pointer_move(x, y);
        world.rt.pointer_down(x, y);
        world.rt.pointer_up(x, y);
        world.frame();
    };
    let mut busy = to_push();
    busy.syncing = Some(skillbinder_proto::SyncAction::Refresh);
    world.publish(busy);
    undo(&mut world);
    assert!(world.shows("toast-message"), "it waits for the check");
    assert!(world.rt.state.gate.attempt.is_none());
    world.publish(to_push());
    undo(&mut world);
    assert!(world.rt.state.gate.attempt.is_some(), "Discard runs");
    assert!(!world.shows("toast-message"));
}
