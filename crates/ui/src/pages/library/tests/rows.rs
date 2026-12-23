use super::library;
use crate::activity::Activity;
use crate::dialogs::DialogState;
use crate::snapshot_query::fixture::{Fixture, HOME, id};
use crate::testing::World;
use rune::{Key, PointerPress};
use skillbinder_proto::{
    AppSnapshot, CopyState, Drift, ManagedCopy, UpdateCheck, ValidationMessage, ValidationStatus,
};

/// pdf has a failed update, is New, changed outside SkillBinder, and passes validation with a
/// warning; sql has a copy that could not be written and one the user kept.
fn marked() -> AppSnapshot {
    let mut snapshot = Fixture::new()
        .agent("cursor", "Cursor", ".cursor/skills", ".cursor/skills", true)
        .skill("pdf", "Read PDFs.", None)
        .update("pdf", UpdateCheck::Available)
        .drift("pdf", Drift::Restorable)
        .skill("sql", "Write SQL.", None)
        .build();
    if let Some(update) = snapshot.updates.get_mut(&id("pdf")) {
        update.failure = Some("The source is gone.".to_owned());
    }
    if let Some(library) = &mut snapshot.library {
        if let Some(pdf) = library.library.skills.first_mut() {
            pdf.new = true;
        }
        if let Some(details) = library.details.get_mut(&id("pdf")) {
            details.validation = ValidationStatus::Warning;
            details.messages = vec![ValidationMessage {
                status: ValidationStatus::Warning,
                message: "The description is long.".to_owned(),
            }];
        }
        let copy = |directory: &str, state| ManagedCopy {
            skill: id("sql"),
            directory: directory.to_owned(),
            state,
        };
        library.copies = vec![
            copy(&format!("{HOME}/.cursor/skills"), CopyState::Skipped),
            copy(
                &format!("{HOME}/code/x"),
                CopyState::NotApplied("No access.".into()),
            ),
        ];
    }
    snapshot
}

#[test]
fn a_row_marks_its_update_and_failure_new_drift_and_validation() {
    let world = World::showing(marked());
    assert_eq!(
        world.help_of("update-pdf").as_deref(),
        Some("Update available\nCouldn't update: The source is gone.")
    );
    assert_eq!(world.text_of("new-pdf").as_deref(), Some("New"));
    assert_eq!(
        world.help_of("drift-pdf").as_deref(),
        Some("Changed outside SkillBinder")
    );
    assert_eq!(
        world.help_of("validation-pdf").as_deref(),
        Some("Passes validation with warnings\nThe description is long.")
    );
    assert!(
        ["update-sql", "new-sql", "drift-sql", "validation-sql"]
            .iter()
            .all(|key| !world.shows(key))
    );
}

#[test]
fn a_rows_warning_glyph_counts_its_copies_and_opens_their_review() {
    let mut world = World::showing(marked());
    assert!(!world.shows("unsettled-pdf"));
    assert_eq!(
        world.help_of("unsettled-sql").as_deref(),
        Some("2 copies need review")
    );
    world.rt.click("unsettled-sql");
    world.frame();
    let titled = world.rt.elements().into_iter().any(|element| {
        element.role == "dialog" && element.label.as_deref() == Some("Skill copies")
    });
    assert!(titled, "the review of sql's copies opened");
    assert_eq!(
        world.keys("copies-review-row-").len(),
        2,
        "the kept copy is listed too"
    );
}

#[test]
fn copies_that_start_asking_open_the_review_once() {
    let mut world = World::showing(library());
    let mut asking = library();
    if let Some(library) = &mut asking.library {
        library.copies = vec![ManagedCopy {
            skill: id("pdf"),
            directory: format!("{HOME}/.claude/skills"),
            state: CopyState::Conflict,
        }];
    }
    world.publish(asking.clone());
    world.frame();
    let open = |world: &World| {
        let window = world.rt.state.window.as_ref();
        window.is_some_and(|window| matches!(window.dialog, DialogState::CopiesReview(_)))
    };
    assert!(open(&world), "the review opened by itself");
    world.rt.update(|s, _| {
        if let Some(window) = &mut s.window {
            window.dialog = DialogState::None;
        }
    });
    world.publish(asking);
    world.frame();
    assert!(!open(&world), "a copy asks once");
}

#[test]
fn copies_that_start_asking_while_a_review_is_open_are_seen() {
    let conflict = |slug: &str| ManagedCopy {
        skill: id(slug),
        directory: format!("{HOME}/.claude/skills"),
        state: CopyState::Conflict,
    };
    let with = |copies: Vec<ManagedCopy>| {
        let mut snapshot = library();
        if let Some(library) = &mut snapshot.library {
            library.copies = copies;
        }
        snapshot
    };
    let listed = |world: &World| match world.rt.state.window.as_ref().map(|w| &w.dialog) {
        Some(DialogState::CopiesReview(review)) => Some(review.len()),
        _ => None,
    };
    let close = |world: &mut World| {
        world.rt.update(|s, _| {
            if let Some(window) = &mut s.window {
                window.dialog = DialogState::None;
            }
        });
        world.frame();
    };
    let mut world = World::showing(library());
    world.publish(with(vec![conflict("pdf")]));
    world.frame();
    assert_eq!(listed(&world), Some(1));
    world.publish(with(vec![conflict("pdf"), conflict("sql")]));
    world.frame();
    assert_eq!(listed(&world), Some(2), "the open review takes sql in");
    assert_eq!(
        world.keys("copies-review-row-").len(),
        2,
        "and shows its row"
    );
    close(&mut world);
    assert_eq!(listed(&world), None, "both were seen");

    let mut world = World::showing(with(vec![conflict("pdf")]));
    world.frame();
    close(&mut world);
    world
        .rt
        .update(|s, _| crate::dialogs::copies_review::open_skill(s, &id("pdf")));
    world.frame();
    world.publish(with(vec![conflict("pdf"), conflict("zip")]));
    world.frame();
    assert_eq!(listed(&world), Some(1), "pdf's review keeps to pdf");
    close(&mut world);
    assert_eq!(
        listed(&world),
        Some(2),
        "zip, unseen, opens the review once pdf's closes"
    );
}

fn menu_at(world: &mut World, slug: &str) {
    let press = PointerPress { x: 40.0, y: 40.0 };
    let skill = id(slug);
    world.rt.update(move |s, _| {
        if let Some(window) = &mut s.window {
            window.pages.library.menu = Some(super::super::Menu::Skill {
                id: skill.clone(),
                at: press,
                moving: true,
            });
        }
    });
    world.frame();
}

#[test]
fn a_rows_update_opens_only_its_own_review_and_changes_nothing() {
    let mut snapshot = library();
    snapshot.bootstrap.git_version = Some("2.47.0".into());
    if let Some(zip) = snapshot.updates.get(&id("zip")).cloned() {
        snapshot.updates.insert(id("sql"), zip);
    }
    let mut world = World::showing(snapshot.clone());
    menu_at(&mut world, "sql");
    assert!(!world.disabled("update-skill"));
    world.rt.click("update-skill");
    world.pass(0.5);
    let elements = world.rt.elements();
    let dialogs = elements.iter().filter(|e| e.role == "dialog");
    let dialogs: Vec<_> = dialogs.filter_map(|e| e.label.as_deref()).collect();
    assert_eq!(dialogs, ["Update sql"]);
    assert!(world.rt.state.gate.attempt.is_none(), "nothing updates yet");
    assert!(world.shows("update-zip") && world.shows("update-sql"));
    world.press(Key::Escape);
    world.pass(0.5);
    assert!(world.focus_within("skill-row-sql"), "its row has the focus");

    menu_at(&mut world, "pdf");
    assert!(!world.shows("update-skill"), "pdf has no update");
    snapshot.bootstrap.git_version = None;
    world.publish(snapshot);
    menu_at(&mut world, "zip");
    assert!(world.disabled("update-skill"), "updating needs Git");
}

#[test]
fn move_to_folder_checks_the_skills_folder_and_files_it_as_short_work() {
    let mut world = World::showing(library());
    menu_at(&mut world, "pdf");
    assert!(world.shows("move-to-folder"));
    assert!(world.has_state("move-folder-work", "checked"));
    assert!(!world.has_state("move-folder-none", "checked"));
    world.rt.click("move-folder-none");
    world.frame();
    assert!(
        world.rt.state.gate.attempt.is_some(),
        "the move runs as short work"
    );
    let menu = world
        .rt
        .state
        .window
        .as_ref()
        .map(|w| w.pages.library.menu.is_some());
    assert_eq!(menu, Some(false), "the menu closed");
    let mut moved = library();
    if let Some(library) = &mut moved.library
        && let Some(pdf) = library.library.skills.first_mut()
    {
        pdf.folder_id = None;
    }
    world.rt.update(|s, _| s.gate.attempt = None);
    world.publish(moved);
    menu_at(&mut world, "pdf");
    assert!(
        world.has_state("move-folder-none", "checked"),
        "the menu checks where the library files it now"
    );
    assert!(!world.has_state("move-folder-work", "checked"));
}

#[test]
fn active_in_the_preset_turns_a_skill_on_through_the_strip() {
    let mut world = World::showing(library());
    menu_at(&mut world, "sql");
    world.rt.click("toggle-active");
    world.frame();
    let running = world.rt.state.gate.running().cloned();
    assert_eq!(
        running,
        Some(Activity::Placing {
            skill: "sql".to_owned(),
            place: "Default".to_owned(),
            on: true,
        })
    );
}
