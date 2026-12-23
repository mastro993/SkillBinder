//! The skill page headless (ADR 0046, layer 1). `crates/ui` writes no skill files, so a fixture
//! file lands through the page's own landing.

use super::landed;
use crate::snapshot_query::fixture::{Fixture, HOME, id};
use crate::state::{Route, State};
use crate::testing::World;
use skillbinder_proto::{
    AppSnapshot, CopyState, Drift, ManagedCopy, SkillPreview, SkillUpdate, UpdateCheck,
    UpdateOutcome,
};

const SOURCE: &str = "\
---
name: pdf
description: Read PDFs.
---

# Reading

See [the guide](https://example.com/guide).
";

/// pdf with an update and sql without one, in the active Default preset's library, with Git.
fn library() -> AppSnapshot {
    let mut snapshot = Fixture::new()
        .skill("pdf", "Read PDFs.", None)
        .update("pdf", UpdateCheck::Available)
        .skill("sql", "Write SQL.", None)
        .build();
    snapshot.bootstrap.git_version = Some("2.47.0".into());
    snapshot
}

/// The app showing `snapshot` on `slug`'s page.
fn opened(snapshot: AppSnapshot, slug: &str) -> World {
    let mut world = World::showing(snapshot);
    go(&mut world, slug);
    world
}

fn go(world: &mut World, slug: &str) {
    let route = Route::Skill(id(slug));
    world.rt.update(move |s, _| s.navigate(|nav| nav.go(route)));
    world.frame();
}

fn file(slug: &str, text: Option<&str>) -> SkillPreview {
    SkillPreview {
        skill_id: id(slug),
        entries: Vec::new(),
        text: text.map(str::to_owned),
        unavailable: None,
    }
}

/// The page's read brings `preview`.
fn read(world: &mut World, preview: SkillPreview) {
    world.rt.update(move |s: &mut State, _| {
        let window = s.window.as_ref().unwrap_or_else(|| panic!("no window"));
        let attempt = window.pages.skill.read;
        let attempt = attempt.unwrap_or_else(|| panic!("the page reads no file"));
        landed(s, attempt, Ok(preview));
    });
    world.frame();
}

fn text_starting(world: &World, start: &str) -> Option<String> {
    let elements = world.rt.elements();
    let mut texts = elements.into_iter().filter_map(|element| element.text);
    texts.find(|text| text.starts_with(start))
}

#[test]
fn the_page_shows_its_header_and_skill_file_and_a_link_opens_in_the_browser() {
    let mut world = opened(library(), "pdf");
    assert!(world.shows_text("pdf"), "the breadcrumb ends in the slug");
    assert!(!world.shows("skill-pdf"), "the file has not been read");
    read(&mut world, file("pdf", Some(SOURCE)));
    assert!(world.shows("skill-pdf-frontmatter"));
    assert!(world.shows_text("Reading"));
    world.rt.click("https://example.com/guide");
    world.frame();
    assert_eq!(world.rt.take_url_requests(), ["https://example.com/guide"]);
}

#[test]
fn library_in_the_header_leads_back() {
    let mut world = opened(library(), "pdf");
    world.rt.click("crumb-library");
    world.frame();
    assert!(world.shows("skill-row-pdf"));
    assert!(!world.shows("skill-page"));
}

#[test]
fn a_file_that_cannot_be_shown_says_why() {
    let mut world = opened(library(), "pdf");
    let mut preview = file("pdf", None);
    preview.unavailable = Some("SKILL.md is not text.".to_owned());
    read(&mut world, preview);
    assert_eq!(
        world.text_of("skill-unavailable").as_deref(),
        Some("SKILL.md is not text.")
    );
}

#[test]
fn a_read_that_lands_after_another_pages_is_dropped() {
    let mut world = opened(library(), "pdf");
    let stale = world
        .rt
        .state
        .window
        .as_ref()
        .and_then(|w| w.pages.skill.read);
    let stale = stale.unwrap_or_else(|| panic!("the page reads no file"));
    go(&mut world, "sql");
    world
        .rt
        .update(move |s, _| landed(s, stale, Ok(file("pdf", Some(SOURCE)))));
    world.frame();
    assert!(!world.shows("skill-pdf"));
    read(&mut world, file("sql", Some("# Queries\n")));
    assert!(world.shows("skill-sql"));
}

#[test]
fn a_refused_read_shows_in_the_error_notice() {
    let mut world = opened(library(), "pdf");
    // The engine's own library holds no skill, so its answer is a refusal.
    world.until("the refusal shows", |rt| {
        rt.state.window.as_ref().is_some_and(|w| w.error.is_some())
    });
    assert!(world.shows("skill-page"));
}

#[test]
fn the_notes_say_what_is_out_of_step() {
    let mut snapshot = library();
    snapshot.updates.insert(
        id("pdf"),
        SkillUpdate {
            check: UpdateCheck::Failed("The source is gone.".to_owned()),
            failure: Some("It is blocked.".to_owned()),
        },
    );
    if let Some(library) = &mut snapshot.library {
        library.library.skills[0].drift = Some(Drift::Restorable);
    }
    let mut world = opened(snapshot.clone(), "pdf");
    assert_eq!(
        world.text_of("update-check-note").as_deref(),
        Some("The source is gone.")
    );
    assert_eq!(
        world.text_of("update-failure-note").as_deref(),
        Some("Couldn't update: It is blocked.")
    );
    assert!(world.shows("drift-note"));
    assert!(text_starting(&world, "Changed outside SkillBinder. Reinstall restores").is_some());
    assert!(world.shows("reinstall-pdf"));

    if let Some(library) = &mut snapshot.library {
        library.library.skills[0].drift = Some(Drift::Lost);
    }
    world.publish(snapshot);
    assert!(text_starting(&world, "Changed outside SkillBinder. Neither").is_some());
    assert!(
        !world.shows("reinstall-pdf"),
        "nothing restores lost content"
    );

    go(&mut world, "sql");
    let notes = [
        "drift-note",
        "update-check-note",
        "update-failure-note",
        "copies-note",
    ];
    assert!(notes.iter().all(|note| !world.shows(note)));
}

#[test]
fn the_copies_note_opens_the_skills_review() {
    let mut snapshot = library();
    if let Some(library) = &mut snapshot.library {
        library.copies = ["pdf", "sql"]
            .map(|slug| ManagedCopy {
                skill: id(slug),
                directory: format!("{HOME}/.cursor/skills"),
                state: CopyState::Skipped,
            })
            .into();
    }
    let mut world = opened(snapshot, "sql");
    assert!(text_starting(&world, "1 copy needs review").is_some());
    world.rt.click("copies-review");
    world.frame();
    assert!(world.shows_text("Skill copies"));
    assert!(text_starting(&world, "You kept your copy").is_some());
}

#[test]
fn the_header_offers_update_only_while_the_skill_has_one() {
    let mut world = opened(library(), "sql");
    assert!(!world.shows("update-page-sql"));
    go(&mut world, "pdf");
    assert!(!world.disabled("update-page-pdf"));
    let busy = |world: &mut World, busy: bool| {
        world.rt.update(move |s, _| s.gate.command_change(busy));
        world.frame();
    };
    busy(&mut world, true);
    assert!(world.disabled("update-page-pdf"));
    busy(&mut world, false);
    assert!(!world.disabled("update-page-pdf"));
}

#[test]
fn without_git_the_header_says_it_needs_it() {
    let mut snapshot = library();
    snapshot.bootstrap.git_version = None;
    if let Some(library) = &mut snapshot.library {
        library.library.skills[0].drift = Some(Drift::Restorable);
    }
    let mut world = opened(snapshot, "pdf");
    let needs = [
        ("update-page-pdf", "Install Git to check for updates"),
        ("reinstall-pdf", "Install Git to reinstall"),
    ];
    for (key, why) in needs {
        assert!(world.disabled(key));
        assert_eq!(world.help_of(key).as_deref(), Some(why));
    }
    world.rt.click("update-page-pdf");
    world.frame();
    assert!(!world.shows("update-review-dialog"));
}

#[test]
fn a_refused_reinstall_shows_why_and_frees_the_window() {
    let mut snapshot = library();
    if let Some(library) = &mut snapshot.library {
        library.library.skills[0].drift = Some(Drift::Restorable);
    }
    let mut world = opened(snapshot, "pdf");
    world.rt.click("reinstall-pdf");
    world.frame();
    assert!(world.disabled("reinstall-pdf"), "it runs");
    // The engine's own library holds no skill, so its answer is a refusal.
    world.until("the reinstall returns", |rt| {
        rt.state.gate.attempt.is_none()
    });
    let error = world.rt.state.window.as_ref().and_then(|w| w.error.clone());
    assert!(error.is_some());
}

#[test]
fn an_outcome_shows_until_the_page_changes() {
    let mut world = opened(library(), "pdf");
    let outcome = UpdateOutcome {
        updated: vec![id("pdf")],
        failed: Vec::new(),
    };
    world
        .rt
        .update(move |s, _| crate::skill_updates::show_outcome(s, outcome));
    world.frame();
    assert_eq!(
        world.text_of("skill-update-outcome").as_deref(),
        Some("Updated 1 · 0 failed")
    );
    go(&mut world, "sql");
    assert!(!world.shows("skill-update-outcome"));
}

/// An update or a reinstall from the command line, or a Pull, tells the window nothing else.
#[test]
fn a_change_of_the_skills_content_reads_its_file_again() {
    let mut world = opened(library(), "pdf");
    let changed = |world: &mut World, slug: &str| {
        let mut snapshot = library();
        let skills = snapshot.library.iter_mut();
        let mut skills = skills.flat_map(|library| &mut library.library.skills);
        let skill = skills.find(|skill| skill.id == id(slug));
        skill.unwrap_or_else(|| panic!("no {slug}")).digest = "new".to_owned();
        world.publish(snapshot);
    };
    let newest = |world: &World| {
        let window = world.rt.state.window.as_ref();
        window.and_then(|w| w.pages.skill.read)
    };
    read(&mut world, file("pdf", Some("# Before\n")));
    let first = newest(&world);
    changed(&mut world, "sql");
    assert_eq!(newest(&world), first, "another skill's content changed");
    changed(&mut world, "pdf");
    assert_ne!(newest(&world), first);
    assert!(world.shows_text("Before"), "the old file shows meanwhile");
    read(&mut world, file("pdf", Some("# After\n")));
    assert!(world.shows_text("After"));
}

#[test]
fn a_page_whose_skill_leaves_the_library_gives_way_to_library() {
    let mut world = opened(library(), "pdf");
    let mut gone = library();
    if let Some(library) = &mut gone.library {
        library.library.skills.remove(0);
    }
    world.publish(gone);
    assert!(world.shows("skill-row-sql"));
    assert!(!world.shows("skill-page"));
}

#[test]
fn library_starts_at_its_top_after_a_scrolled_skill_page() {
    let slugs: Vec<String> = (0..60).map(|n| format!("skill-{n:02}")).collect();
    let skills = slugs.iter().fold(Fixture::new(), |fixture, slug| {
        fixture.skill(slug, "One of many.", None)
    });
    let mut world = opened(skills.build(), "skill-00");
    let long = "A line.\n\n".repeat(200);
    read(&mut world, file("skill-00", Some(&long)));
    let offset = |world: &World, key: &str| world.rt.scroll_offset_f64(key).map(|(_, y)| y);
    world.rt.update(|_, tx| tx.scroll_page("skill-page", 2));
    world.frame();
    assert!(offset(&world, "skill-page") > Some(0.0), "it scrolled");
    world.rt.click("crumb-library");
    world.frame();
    let library = offset(&world, "skill-row-skill-00");
    assert!(library.is_none_or(|y| y == 0.0), "Library at {library:?}");
}
