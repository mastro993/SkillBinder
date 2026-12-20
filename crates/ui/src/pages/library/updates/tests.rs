use super::finished;
use crate::snapshot_query::fixture::{Fixture, id};
use crate::state::Route;
use crate::testing::World;
use skillbinder_proto::{AppError, AppSnapshot, ErrorCategory, UpdateCheck, UpdateOutcome};

fn with_git(mut snapshot: AppSnapshot) -> AppSnapshot {
    snapshot.bootstrap.git_version = Some("2.47.0".to_owned());
    snapshot
}

fn outcome() -> UpdateOutcome {
    UpdateOutcome {
        updated: vec![id("pdf")],
        failed: vec![id("sql")],
    }
}

/// The one update control the header ends in, and its tooltip.
fn control(world: &World) -> Option<(String, String)> {
    let keys = [
        "library-update-progress",
        "library-checking",
        "library-check-updates-needs-git",
        "library-check-updates",
        "library-update-skills",
    ];
    let shown: Vec<&str> = keys.into_iter().filter(|key| world.shows(key)).collect();
    match shown.as_slice() {
        [key] => Some(((*key).to_owned(), world.help_of(key).unwrap_or_default())),
        _ => None,
    }
}

#[test]
fn the_header_shows_one_update_control_for_what_the_snapshot_says() {
    let quiet = Fixture::new().skill("pdf", "Read PDFs.", None).build();
    let mut world = World::showing(quiet.clone());
    world.frame();
    let expect = |key: &str, help: &str| Some((key.to_owned(), help.to_owned()));
    let needs_git = expect(
        "library-check-updates-needs-git",
        "Install Git to check for updates",
    );
    assert_eq!(control(&world), needs_git);
    world.publish(with_git(quiet.clone()));
    assert_eq!(
        control(&world),
        expect("library-check-updates", "Check for skill updates")
    );
    let available = Fixture::new()
        .skill("pdf", "Read PDFs.", None)
        .update("pdf", UpdateCheck::Available)
        .build();
    world.publish(with_git(available.clone()));
    assert_eq!(
        control(&world),
        expect("library-update-skills", "Update skills")
    );
    let mut checking = with_git(available.clone());
    checking.checking = true;
    world.publish(checking);
    assert_eq!(
        control(&world),
        expect("library-checking", "Checking skill updates")
    );
    let mut updating = with_git(available);
    updating.updating = Some((1, 3));
    world.publish(updating);
    assert_eq!(
        control(&world),
        expect("library-update-progress", "Updating 1 of 3 skills")
    );
}

#[test]
fn a_run_finishes_with_a_new_outcome_or_by_ending() {
    let none = Fixture::new().build();
    let mut done = none.clone();
    done.update_all_outcome = Some(outcome());
    let mut running = done.clone();
    running.updating = Some((0, 2));
    assert_eq!(finished(&none, &done), Some(&outcome()), "a new outcome");
    assert_eq!(
        finished(&running, &done),
        Some(&outcome()),
        "the same outcome once a run ends"
    );
    assert_eq!(finished(&done, &done), None, "an outcome already shown");
    assert_eq!(finished(&done, &none), None, "no outcome");
}

#[test]
fn the_outcome_shows_above_the_list_until_the_page_changes() {
    let base = Fixture::new()
        .skill("pdf", "Read PDFs.", None)
        .skill("sql", "Write SQL.", None);
    let mut running = with_git(base.build());
    running.updating = Some((1, 2));
    let mut world = World::showing(running.clone());
    world.frame();
    assert!(!world.shows("library-update-outcome"));
    let mut done = running;
    done.updating = None;
    done.update_all_outcome = Some(outcome());
    world.publish(done);
    assert_eq!(
        world.text_of("library-update-outcome").as_deref(),
        Some("Updated 1 · 1 failed")
    );
    world.rt.update(|s, _| {
        s.navigate(|nav| nav.go(Route::Sync));
        s.navigate(|nav| nav.go(Route::Library));
    });
    world.frame();
    assert!(
        !world.shows("library-update-outcome"),
        "the outcome clears when the page changes"
    );
}

#[test]
fn a_new_check_or_update_clears_what_the_last_refused_one_showed() {
    let refused = |world: &mut World| {
        world.rt.update(|s, _| {
            if let Some(window) = &mut s.window {
                let error = AppError::new(ErrorCategory::Validation, "Git could not read it.", "");
                window.error = Some(error);
            }
        });
        world.frame();
    };
    // The started work may fail at once and show its own error; only the refused one must go.
    let cleared = |world: &World| {
        let window = world.rt.state.window.as_ref();
        window.is_some_and(|window| {
            window
                .error
                .as_ref()
                .is_none_or(|error| error.message != "Git could not read it.")
        })
    };
    let quiet = with_git(Fixture::new().skill("pdf", "Read PDFs.", None).build());
    let mut world = World::showing(quiet);
    world.frame();
    refused(&mut world);
    world.rt.click("library-check-updates");
    assert!(cleared(&world), "a check clears the notice");
    let available = Fixture::new()
        .skill("pdf", "Read PDFs.", None)
        .update("pdf", UpdateCheck::Available)
        .build();
    let mut world = World::showing(with_git(available));
    world.frame();
    refused(&mut world);
    world.rt.click("library-update-skills");
    assert!(cleared(&world), "Update all clears the notice");
}
