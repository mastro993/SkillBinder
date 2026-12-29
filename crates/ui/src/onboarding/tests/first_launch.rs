//! A first launch on the real engine, from its first step into Library, and what a relaunch opens
//! (criteria 1 and 4).

use super::{heading, step};
use crate::testing::World;
use rune::Key;
use skillbinder_engine::{EngineConfig, GitSearch};

/// No Git on this computer.
fn without_git(config: &mut EngineConfig) {
    config.git_search = GitSearch::Directory(config.home.join("no-git"));
}

fn waits(world: &mut World, what: &str, expected: (String, String)) {
    world.until(what, |rt| {
        let elements = rt.elements();
        let text = |key: &str| {
            let mut shown = elements.iter().filter(|e| !e.exiting);
            let found = shown.find(|e| e.key.as_deref() == Some(key));
            found.and_then(|e| e.text.clone()).unwrap_or_default()
        };
        (text("onboarding-eyebrow"), text("onboarding-title")) == expected
    });
}

#[test]
fn a_first_launch_with_git_opens_choose_your_agents_as_the_first_of_two_steps() {
    let mut world = World::fresh(|_| {});
    world.frame();
    assert_eq!(heading(&world), step(1, 2, "Choose your agents"));
    assert!(!world.shows("onboarding-back"), "nothing comes before it");
    assert!(!world.shows("sidebar"), "it stands in place of the shell");
    assert!(!world.shows("library"));
}

#[test]
fn without_git_it_walks_every_step_into_a_library_that_is_a_plain_folder() {
    let mut world = World::fresh(without_git);
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Install Git"));
    world.rt.click("onboarding-skip-git");
    waits(
        &mut world,
        "Skip moves on",
        step(2, 3, "Choose your agents"),
    );
    assert_eq!(
        world.text_of("onboarding-lead").as_deref(),
        Some("No agents found on this computer. SkillBinder will ask when it finds one.")
    );

    // A relaunch opens the first step not done, and Back still returns to the skipped one.
    let mut world = world.relaunch();
    world.frame();
    assert_eq!(heading(&world), step(2, 3, "Choose your agents"));
    world.rt.click("onboarding-back");
    world.frame();
    assert_eq!(heading(&world), step(1, 3, "Install Git"));
    assert!(!world.shows("onboarding-skip-git"), "it was skipped");
    world.rt.click("onboarding-continue");
    world.frame();
    assert_eq!(heading(&world), step(2, 3, "Choose your agents"));

    world.rt.click("onboarding-next");
    waits(
        &mut world,
        "Continue saves",
        step(3, 3, "Import your skills"),
    );
    world.until("the scan finds nothing", |rt| {
        rt.find("onboarding-next").is_some()
    });
    assert_eq!(
        world.text_of("onboarding-lead").as_deref(),
        Some("No skills to import were found in your agents.")
    );
    world.rt.click("onboarding-next");
    world.until("Continue finishes into Library", |rt| {
        rt.find("library").is_some()
    });
    world.pass(1.0);
    assert!(!world.shows("onboarding"));
    assert!(world.rt.state.snapshot.library.is_some());
    assert_eq!(world.rt.state.snapshot.bootstrap.git_version, None);
    assert_eq!(
        world.help_of("library-check-updates-needs-git").as_deref(),
        Some("Install Git to check for updates")
    );

    let mut world = world.relaunch();
    world.frame();
    assert!(!world.shows("onboarding"), "it finished once and for all");
}

#[test]
fn return_presses_the_focused_button_and_escape_does_nothing() {
    let mut world = World::fresh(without_git);
    world.frame();
    world.press(Key::Tab);
    // On Linux the engine offers the package manager's command, whose Copy comes first.
    if world.shows("git-command-copy") {
        world.press(Key::Tab);
    }
    assert!(world.focus_within("onboarding-skip-git"));
    world.press(Key::Escape);
    assert_eq!(heading(&world), step(1, 3, "Install Git"));
    world.press(Key::Enter);
    waits(&mut world, "Return skips", step(2, 3, "Choose your agents"));
}
