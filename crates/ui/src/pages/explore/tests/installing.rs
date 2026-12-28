//! Installing. `crates/ui` writes no Git source, so an install lands through the page's own
//! landing; the engine's real refusals are used where an unreachable source gives them.

use super::*;
use crate::pages::explore::install::installed;
use crate::pages::explore::repositories::installed_all;
use skillbinder_proto::{
    AppError, InstallAllOutcome, InstallAllProgress, InstallFailure, InstallState,
};

fn install(owner: &str, slug: &str) -> String {
    format!("explore-install-{}", key(owner, slug))
}

fn toast(world: &World) -> Option<String> {
    world.text_of("toast-message")
}

/// Presses the toast's action named `name`.
fn act(world: &mut World, name: &str) {
    let elements = world.rt.elements();
    let action = elements
        .iter()
        .find(|e| e.role == "button" && e.accessible_name.as_deref() == Some(name));
    let rect = action.unwrap_or_else(|| panic!("no {name}")).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    world.rt.pointer_move(x, y);
    world.rt.pointer_down(x, y);
    world.rt.pointer_up(x, y);
    world.frame();
}

#[test]
fn install_spins_while_it_runs_then_reads_in_library() {
    let mut world = explore(world());
    let button = install("northwind", "pdf-tools");
    assert_eq!(world.name_of(&button).as_deref(), Some("Install pdf-tools"));
    assert!(!world.disabled(&button));
    let mut installing = super::world();
    let run = key("northwind", "pdf-tools");
    let installs = &mut installing.explore.installs;
    installs.insert(run, InstallState::Installing);
    world.publish(installing);
    let name = world.name_of(&button);
    assert_eq!(name.as_deref(), Some("Installing pdf-tools"));
    assert!(world.disabled(&button));
    let other = install("lumen", "ui-review");
    assert!(!world.disabled(&other), "the rest stays usable");

    let mut landed = super::world();
    let library = landed.library.as_mut();
    let library = library.unwrap_or_else(|| panic!("no library"));
    let mut skill = library.library.skills[0].clone();
    skill.id = id("pdf-tools");
    library.library.skills.push(skill);
    library.keys.insert("pdf-tools".into(), id("pdf-tools"));
    hold(
        &mut landed,
        "pdf-tools",
        "https://github.com/northwind/skills",
    );
    world.publish(landed);
    assert!(!world.shows(&button));
    let marks = world.keys("in-library").len();
    assert_eq!(marks, 2, "docx and pdf-tools");
}

#[test]
fn a_press_installs_without_opening_the_detail() {
    let mut world = explore(world());
    let button = install("northwind", "pdf-tools");
    click(&mut world, &button);
    assert!(!world.shows("skill-detail-dialog"), "the card keeps shut");
    // The engine has no Git, so its answer is a failure, which it keeps for the skill.
    world.until("the engine answers", |rt| {
        let installs = rt.state.svc.client.snapshot().explore.installs.clone();
        let install = installs.get(&key("northwind", "pdf-tools"));
        matches!(install, Some(InstallState::Failed(_)))
    });
    assert!(!world.shows("toast-message"), "nothing landed");
}

#[test]
fn an_install_lands_with_a_toast_that_shows_the_skill_in_library() {
    let slugs: Vec<String> = (0..60).map(|n| format!("skill-{n:02}")).collect();
    let library = slugs
        .iter()
        .fold(Fixture::new().folder("work", "Work"), |f, slug| {
            f.skill(slug, "One of many.", None)
        });
    let mut world = World::showing(library.build());
    // Library is narrowed to an empty folder and to skills with an update.
    click(&mut world, "folder-work");
    click(&mut world, "library-filter-updates");
    go(&mut world);
    world.rt.update(|s, _| installed(s, "skill-50".to_owned()));
    world.frame();
    assert_eq!(toast(&world).as_deref(), Some("Installed skill-50"));
    assert!(world.shows("explore"), "the user stays on Explore");
    act(&mut world, "Show in Library");
    world.pass(0.1);
    assert_eq!(route(&world.rt.state), Some(&Route::Library));
    assert_eq!(world.keys("skill-row-").len(), 60, "nothing narrows it");
    let page = crate::shell::page_key(&Route::Library);
    let rect = |key: &str| {
        let elements = world.rt.elements();
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.unwrap_or_else(|| panic!("no {key}")).rect
    };
    let (row, page) = (rect("skill-row-skill-50"), rect(&page));
    assert!(page[1] <= row[1] && row[1] + row[3] <= page[1] + page[3]);
    assert_eq!(world.keys("flash-").len(), 1, "it is marked");
    assert!(!world.shows("skill-page"));
    assert!(!world.shows("toast-message"));
}

#[test]
fn show_in_library_works_from_library_itself() {
    let mut world = explore(world());
    click(&mut world, "nav-library");
    click(&mut world, "library-filter-updates");
    assert!(world.keys("skill-row-").is_empty());
    world.rt.update(|s, _| installed(s, "docx".to_owned()));
    world.frame();
    act(&mut world, "Show in Library");
    assert!(world.shows("skill-row-docx"));
}

#[test]
fn a_slug_held_from_elsewhere_and_a_missing_git_say_why_install_is_unavailable() {
    let mut world = explore(world());
    let held = install("lumen", "lint");
    assert!(world.disabled(&held));
    assert_eq!(
        world.help_of(&held).as_deref(),
        Some("Your library has another skill named lint")
    );
    click(&mut world, &held);
    assert!(!world.shows("skill-detail-dialog"));
    assert!(!world.shows("explore-git-line"));

    let mut bare = super::world();
    bare.bootstrap.git_version = None;
    world.publish(bare);
    let button = install("northwind", "pdf-tools");
    assert!(world.disabled(&button));
    let help = Some("Installing needs Git");
    assert_eq!(world.help_of(&button).as_deref(), help);
    assert_eq!(world.text_of("explore-git-line").as_deref(), help);
    let git = world.name_of("explore-install-git");
    assert_eq!(git.as_deref(), Some("Download Git"));
    assert!(world.disabled("explore-install-all-team"));
    click(&mut world, "explore-install-git");
    assert_eq!(
        world.rt.take_url_requests(),
        ["https://git-scm.com/downloads"]
    );
    let window = world.rt.state.window.as_ref();
    assert!(
        window.is_some_and(|window| window.git.checks()),
        "the app looks for Git from here on"
    );
}

#[test]
fn a_failed_install_keeps_install_over_one_line() {
    let mut snapshot = world();
    let failed = key("northwind", "pdf-tools");
    let failure = InstallState::Failed(InstallFailure::Access);
    snapshot.explore.installs.insert(failed.clone(), failure);
    let world = explore(snapshot);
    assert_eq!(
        world
            .text_of(&format!("explore-install-error-{failed}"))
            .as_deref(),
        Some("Couldn't install. Check your access to northwind/skills.")
    );
    assert!(!world.disabled(&install("northwind", "pdf-tools")));
    let elements = world.rt.elements();
    let rect = |key: String| {
        let found = elements.iter().find(|e| e.key.as_ref() == Some(&key));
        found.unwrap_or_else(|| panic!("no {key}")).rect
    };
    let button = rect(install("northwind", "pdf-tools"));
    let line = rect(format!("explore-install-error-{failed}"));
    assert!(
        button[1] + button[3] <= line[1],
        "the line is under Install"
    );
}

#[test]
fn install_all_counts_up_and_ends_with_one_summary_and_one_toast() {
    let mut world = explore(world());
    let button = "explore-install-all-team";
    let name = world.name_of(button);
    assert_eq!(name.as_deref(), Some("Install all (2)"), "docx is held");
    let mut running = super::world();
    let team = RepositoryId("team".to_owned());
    let progress = InstallAllProgress { done: 1, total: 2 };
    running.explore.install_all.insert(team.clone(), progress);
    world.publish(running);
    let line = world.text_of("explore-install-all-progress-team");
    assert_eq!(line.as_deref(), Some("Installing 2 of 2"));
    assert!(!world.shows(button));

    world.publish(super::world());
    let outcome = InstallAllOutcome {
        installed: vec![id("docx")],
        failed: vec![("deploy".to_owned(), InstallFailure::Blocked)],
    };
    world
        .rt
        .update(move |s, _| installed_all(s, team, Ok(outcome)));
    world.frame();
    let ended = Some("Installed 1 · 1 failed");
    assert_eq!(toast(&world).as_deref(), ended);
    let summary = world.text_of("explore-install-all-summary-team");
    assert_eq!(summary.as_deref(), ended);
    let why = world.help_of("explore-install-all-failures-team");
    assert_eq!(
        why.as_deref(),
        Some("Couldn't install deploy: it is blocked.")
    );
    assert!(world.shows(button), "the rest can still be installed");
    act(&mut world, "Show in Library");
    assert_eq!(route(&world.rt.state), Some(&Route::Library));
    go(&mut world);
    assert!(!world.shows("explore-install-all-summary-team"));
}

#[test]
fn install_all_with_nothing_installed_says_so_on_any_page() {
    let mut world = explore(world());
    click(&mut world, "nav-library");
    let outcome = InstallAllOutcome {
        installed: Vec::new(),
        failed: vec![("deploy".to_owned(), InstallFailure::Offline)],
    };
    let team = RepositoryId("team".to_owned());
    world
        .rt
        .update(move |s, _| installed_all(s, team, Ok(outcome)));
    world.frame();
    assert_eq!(toast(&world).as_deref(), Some("Installed 0 · 1 failed"));
    assert!(!world.shows_text("Show in Library"));
}

#[test]
fn install_all_spins_from_the_press_and_a_refusal_shows() {
    let mut world = explore(world());
    let button = "explore-install-all-team";
    click(&mut world, button);
    assert!(world.disabled(button), "it starts");
    // The engine's own world has no such repository, so its answer is a refusal.
    world.until("it returns", |rt| {
        let window = rt.state.window.as_ref();
        window.is_some_and(|w| w.pages.explore.starting.is_empty())
    });
    assert!(!world.disabled(button));

    let team = RepositoryId("team".to_owned());
    let refused = AppError::stale("Refused.");
    world
        .rt
        .update(move |s, _| installed_all(s, team, Err(refused)));
    world.frame();
    assert!(world.shows("global-error"));
}
