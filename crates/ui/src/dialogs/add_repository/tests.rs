//! Adding and removing a repository headless (ADR 0046, layer 1). `crates/ui` writes no Git
//! source, so a listing and an added repository land through the dialog's own landings.

use super::{Lookup, landed, listed, open_in};
use crate::pages::explore::tests::{TEAM, click, explore, repository, world};
use crate::state::State;
use crate::testing::World;
use rune::machine::Attempt;
use rune::{Key, KeyEvent, Mods};
use skillbinder_proto::{AppError, Repository, RepositoryListing, RepositoryProblem};
use std::sync::Arc;

const DIALOG: &str = "add-repository-dialog";
const ADD: &str = "add-repository-confirm";
const URL: &str = "https://github.com/lumen/kits.git";

/// The dialog on an empty field, opened from the section's header.
fn opened() -> World {
    let mut world = explore(world());
    click(&mut world, "explore-add-repository");
    world
}

fn typed(world: &mut World, text: &str) {
    let key = Key::Text(text.to_owned());
    let mods = Mods::NONE;
    world.rt.key(KeyEvent { key, mods });
    world.frame();
}

/// What the dialog waits for: its listing or its Add.
fn waits(s: &mut State) -> Option<Attempt> {
    match &open_in(s.window.as_mut())?.lookup {
        Lookup::Listing(attempt) | Lookup::Adding(attempt, _) => Some(*attempt),
        Lookup::Idle(_) | Lookup::Found(_) | Lookup::Problem(_) => None,
    }
}

fn listing_brings(world: &mut World, listing: Result<Vec<String>, RepositoryProblem>) {
    let listing = listing.map(|slugs| RepositoryListing { slugs });
    world.rt.update(move |s, tx| {
        let attempt = waits(s).unwrap_or_else(|| panic!("nothing is listed"));
        listed(s, attempt, listing, tx);
    });
    world.pass(0.2);
}

fn add_brings(world: &mut World, added: Result<Repository, RepositoryProblem>) {
    world.rt.update(move |s, tx| {
        let attempt = waits(s).unwrap_or_else(|| panic!("nothing is added"));
        landed(s, attempt, added, tx);
    });
    world.pass(0.5);
}

/// The dialog listing [`URL`].
fn listing() -> World {
    let mut world = opened();
    typed(&mut world, URL);
    world.press(Key::Enter);
    world
}

fn slugs(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("kit-{n}")).collect()
}

fn problem(world: &World) -> Option<String> {
    world.text_of("add-repository-problem")
}

#[test]
fn typing_rests_before_the_url_is_listed_and_an_edit_drops_the_listing() {
    let mut world = opened();
    assert!(world.focus_within("add-repository-url"), "typing starts");
    typed(&mut world, URL);
    world.pass(0.4);
    assert!(!world.shows("add-repository-listing"));
    world.pass(0.1);
    let line = world.text_of("add-repository-listing");
    assert_eq!(line.as_deref(), Some("Listing…"));
    assert!(world.disabled(ADD));
    let stale = waits(&mut world.rt.state).unwrap_or_else(|| panic!("nothing is listed"));
    typed(&mut world, "/");
    let late = Ok(RepositoryListing { slugs: slugs(1) });
    world.rt.update(move |s, tx| listed(s, stale, late, tx));
    world.frame();
    assert!(!world.shows("add-repository-found"), "an older URL's");
}

#[test]
fn add_waits_for_the_skills_then_shows_the_new_row_expanded() {
    let mut world = listing();
    listing_brings(&mut world, Ok(slugs(7)));
    let count = world.text_of("add-repository-count");
    assert_eq!(count.as_deref(), Some("lumen/kits · 7 skills"));
    assert!(world.shows_text("kit-0"));
    let list = world.name_of("add-repository-found");
    assert_eq!(list.as_deref(), Some("Skills found"));
    assert!(!world.disabled(ADD));
    world.press(Key::Enter);
    assert_eq!(world.name_of(ADD).as_deref(), Some("Adding"));
    assert!(world.disabled(ADD));

    let kits = repository("kits", URL, &["kit-0"]);
    add_brings(&mut world, Ok(kits.clone()));
    assert!(!world.shows(DIALOG));
    let toast = world.text_of("toast-message");
    assert_eq!(toast.as_deref(), Some("Added lumen/kits"));
    let mut snapshot = crate::pages::explore::tests::world();
    snapshot.explore.repositories = Arc::new(vec![kits]);
    world.publish(snapshot);
    assert_eq!(world.keys("explore-repository-skill-").len(), 1);
}

#[test]
fn each_problem_shows_its_line_and_adds_nothing() {
    let problems = [
        (RepositoryProblem::NotGitUrl, "Not a Git URL"),
        (
            RepositoryProblem::Unreachable,
            "Couldn't reach this repository. Check the URL and your Git access.",
        ),
        (RepositoryProblem::NoSkills, "No skills found"),
        (
            RepositoryProblem::AlreadyAdded,
            "lumen/kits is already added",
        ),
        (RepositoryProblem::NeedsGit, "Adding a repository needs Git"),
        (
            RepositoryProblem::Failed(AppError::stale("The disk is full.")),
            "The disk is full.",
        ),
    ];
    for (found, line) in problems {
        let mut world = listing();
        listing_brings(&mut world, Err(found));
        assert_eq!(problem(&world).as_deref(), Some(line));
        assert!(world.disabled(ADD));
        world.press(Key::Enter);
        assert!(world.shows("add-repository-listing"), "Enter lists again");
    }
    let mut world = listing();
    listing_brings(&mut world, Ok(slugs(1)));
    click(&mut world, ADD);
    add_brings(&mut world, Err(RepositoryProblem::AlreadyAdded));
    assert!(world.shows(DIALOG));
    assert!(problem(&world).is_some());
}

#[test]
fn cancel_and_escape_close_it_and_return_the_focus() {
    let ways: [fn(&mut World); 2] = [
        |world| click(world, "add-repository-cancel"),
        |world| world.press(Key::Escape),
    ];
    for close in ways {
        let mut world = listing();
        close(&mut world);
        world.pass(0.5);
        assert!(!world.shows(DIALOG));
        assert!(world.focus_within("explore-add-repository"));
    }
}

#[test]
fn without_git_the_field_is_inactive_and_install_git_is_offered() {
    let mut snapshot = world();
    snapshot.bootstrap.git_version = None;
    let mut world = explore(snapshot);
    click(&mut world, "explore-add-repository");
    let line = world.text_of("add-repository-needs-git");
    assert_eq!(line.as_deref(), Some("Adding a repository needs Git"));
    assert!(world.shows("add-repository-install-git"));
    assert!(world.disabled(ADD));
}

/// Presses the toast's Undo.
fn undo(world: &mut World) {
    let elements = world.rt.elements();
    let undo = elements
        .iter()
        .find(|e| e.accessible_name.as_deref() == Some("Undo"));
    let rect = undo.unwrap_or_else(|| panic!("no Undo")).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    world.rt.pointer_move(x, y);
    world.rt.pointer_down(x, y);
    world.rt.pointer_up(x, y);
    world.frame();
}

#[test]
fn remove_asks_first_and_undo_adds_the_repository_back() {
    let mut world = explore(world());
    let remove = "explore-remove-repository-team";
    assert_eq!(world.name_of(remove).as_deref(), Some("Remove acme/skills"));
    click(&mut world, remove);
    assert!(
        !world.shows("explore-repository-skill-"),
        "the row keeps shut"
    );
    let dialog = "remove-repository-dialog";
    let title = world.name_of(dialog);
    assert_eq!(title.as_deref(), Some("Remove acme/skills?"));
    let note = world.text_of("remove-repository-note");
    let kept = "Installed skills stay in your library.";
    assert_eq!(note.as_deref(), Some(kept));
    click(&mut world, "remove-repository-cancel");
    world.pass(0.5);
    assert!(world.focus_within(remove));

    click(&mut world, remove);
    click(&mut world, "remove-repository-confirm");
    world.until("it is removed", |rt| rt.state.gate.attempt.is_none());
    world.pass(0.5);
    assert!(!world.shows(dialog));
    let toast = world.text_of("toast-message");
    assert_eq!(toast.as_deref(), Some("Removed acme/skills"));
    undo(&mut world);
    // The engine's own world takes the repository back with its listing.
    world.until("Undo adds it back", |rt| {
        let snapshot = rt.state.svc.client.snapshot();
        let repositories = &snapshot.explore.repositories;
        repositories.iter().any(|repository| repository.url == TEAM)
    });
    assert!(!world.shows("toast-message"));
}
