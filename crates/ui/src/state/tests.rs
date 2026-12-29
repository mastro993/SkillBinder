use super::State;
use crate::testing::World;
use rune::{CloseResponse, QuitReason, Tx};
use skillbinder_proto::command_line::Request;

#[test]
fn quitting_runs_the_quit_hook_once() {
    let mut world = World::live();
    world.rt.request_quit(QuitReason::User);
    world.rt.request_quit(QuitReason::User);
    assert_eq!(world.quits(), 1);
}

// The headless runtime has no native window to fail, so these hand over what Rune would report.

#[test]
fn a_launch_window_that_cannot_open_quits_the_app_as_failed_once() {
    let mut world = World::live();
    world.rt.state.opening = true;
    let failed = |s: &mut State, tx: &mut Tx| super::window_failed(s, "no display".into(), tx);
    world.rt.update(move |s, tx| assert!(failed(s, tx)));
    assert_eq!(world.quits(), 1);
    assert_eq!(world.rt.state.open_failed(), Some("no display"));
    world.rt.update(move |s, tx| assert!(!failed(s, tx)));
    assert_eq!(world.quits(), 1);
}

#[test]
fn a_window_that_cannot_open_after_launch_leaves_the_app_running() {
    let mut world = World::background();
    world.rt.update(|s, tx| {
        assert!(!super::window_failed(s, "no display".to_owned(), tx));
    });
    assert_eq!(world.quits(), 0);
    assert_eq!(world.rt.state.open_failed(), None);
}

#[test]
fn closing_the_window_with_no_command_closes_it() {
    let mut world = World::live();
    assert_eq!(world.rt.request_close(), CloseResponse::Close);
    assert!(world.rt.state.window.is_none());
    assert!(world.rt.window_closed());
}

#[test]
fn closing_the_window_while_a_command_is_connected_hides_it_for_the_command() {
    let mut world = World::live();
    let connection = world.commands.connect();
    world.frame();
    assert_eq!(world.rt.request_close(), CloseResponse::Defer);
    assert!(world.rt.state.window.is_none());
    assert!(!world.rt.window_closed());
    drop(connection);
    world.frame();
    assert_eq!(world.rt.state.connected, 0);
}

#[test]
fn a_background_launch_has_no_window_until_a_command_opens_it() {
    let mut world = World::background();
    assert!(world.rt.state.window.is_none());
    assert!(!world.shows("library"));
    let connection = world.commands.connect();
    let _open = connection.run(Request::Open);
    world.frame();
    assert!(world.rt.state.window.is_some());
}

#[test]
fn regaining_the_focus_refreshes_the_app_as_launch_does() {
    let mut world = World::live();
    let scans = world.scans();
    world.until("launch scans", |_| scans() == 1);
    world.rt.window_focus(true);
    world.pass(0.5);
    assert_eq!(scans(), 1, "the first focus is the launch's own");
    world.rt.window_focus(false);
    world.rt.window_focus(true);
    world.until("the window's return scans again", |_| scans() == 2);
}
