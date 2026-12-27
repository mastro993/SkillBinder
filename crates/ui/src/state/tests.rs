use crate::testing::World;
use rune::{CloseResponse, QuitReason};
use skillbinder_proto::command_line::Request;

#[test]
fn quitting_runs_the_quit_hook_once() {
    let mut world = World::live();
    world.rt.request_quit(QuitReason::User);
    world.rt.request_quit(QuitReason::User);
    assert_eq!(world.quits(), 1);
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
