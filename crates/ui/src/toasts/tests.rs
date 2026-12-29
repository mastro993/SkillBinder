use super::{hover, show};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;

fn toasted(message: &str) -> World {
    let mut world = World::showing(Fixture::new().build());
    let message = message.to_owned();
    world.rt.update(move |s, _| {
        if let Some(window) = &mut s.window {
            show(window, message);
        }
    });
    world.frame();
    world
}

fn message(world: &World) -> Option<String> {
    world.text_of("toast-message")
}

#[test]
fn a_toast_closes_after_5_seconds_and_a_newer_one_replaces_it() {
    let mut world = toasted("Switched to Review");
    assert_eq!(message(&world).as_deref(), Some("Switched to Review"));
    world.pass(4.5);
    world.rt.update(|s, _| {
        if let Some(window) = &mut s.window {
            show(window, "Imported 2 skills".into());
        }
    });
    world.frame();
    assert_eq!(world.keys("toast-message").len(), 1);
    assert_eq!(message(&world).as_deref(), Some("Imported 2 skills"));
    world.pass(4.8);
    assert!(
        world.shows("toast-message"),
        "the newer one has its own time"
    );
    world.pass(0.3);
    assert!(!world.shows("toast-message"));
}

#[test]
fn the_pointer_on_the_toast_pauses_it_and_shows_its_close_button() {
    let mut world = toasted("Switched to Review");
    let buttons = |world: &World| {
        let elements = world.rt.elements();
        elements
            .iter()
            .filter(|element| element.role == "button")
            .count()
    };
    let before = buttons(&world);
    world.pass(1.0);
    world.rt.update(|s, tx| hover(s, true, tx));
    world.frame();
    assert_eq!(buttons(&world), before + 1, "the close button shows");
    world.pass(10.0);
    assert!(world.shows("toast-message"), "paused while hovered");
    world.rt.update(|s, tx| hover(s, false, tx));
    world.pass(3.9);
    assert!(world.shows("toast-message"), "4 seconds were left");
    world.pass(0.2);
    assert!(!world.shows("toast-message"));
}

#[cfg(feature = "native-test")]
#[test]
fn a_held_toast_stays_and_once_released_shows_its_whole_time() {
    let mut world = toasted("Switched to Review");
    world.rt.update(|s, _| s.holds.toast = true);
    world.pass(8.0);
    assert!(world.shows("toast-message"));
    world.rt.update(|s, _| s.holds.toast = false);
    world.pass(4.9);
    assert!(world.shows("toast-message"));
    world.pass(0.2);
    assert!(!world.shows("toast-message"));
}
