//! Import under the strip, the refused plan prepared again, the versions a row chooses
//! between, and leaving without importing (criteria 6 and 7).

use super::super::{Phase, version_planned};
use super::{DIALOG, check, description_of, dialog, found, name_of, open, version, world};
use crate::activity::Activity;
use crate::pages::import::found::location_label;
use crate::snapshot_query::fixture::HOME;
use crate::state::Change;
use rune::Key;
use skillbinder_proto::{AppError, CandidateId};

#[test]
fn import_closes_the_dialog_under_the_strip_and_a_refused_plan_reopens_with_its_ticks() {
    let shown = found(vec![
        version("review", true),
        version("lint", true),
        version("tdd", false),
    ]);
    let mut world = world(&shown, &[]);
    open(&mut world, shown);
    world.rt.click("import-check-lint");
    world.frame();
    assert_eq!(
        name_of(&world, "import-apply").as_deref(),
        Some("Import 2 skills")
    );

    world.rt.click("import-apply");
    world.frame();
    assert!(!world.shows(DIALOG), "the dialog closes");
    assert_eq!(
        world.rt.state.gate.change,
        Some(Change::Running(Activity::Importing { skills: 2 }))
    );
    let strip = world
        .rt
        .state
        .window
        .as_ref()
        .and_then(|window| window.strip.as_ref());
    assert!(strip.is_some(), "the strip follows the import");

    // The engine never prepared the fixture's plan, so it refuses it as stale.
    world.until("the refused import reopens the dialog", |rt| {
        rt.find(DIALOG).is_some()
    });
    // Its entrance settles before assistive technology reads its rows.
    world.pass(0.5);
    assert_eq!(
        world.text_of("import-changed").as_deref(),
        Some("The list changed since the scan. Check it and import again.")
    );
    assert!(
        !world.shows("global-error"),
        "the dialog says it instead of the error"
    );
    assert_eq!(check(&world, "import-check-review"), "ticked");
    assert_eq!(
        check(&world, "import-check-lint"),
        "unticked",
        "the ticks are kept"
    );
    assert!(dialog(&world).pending.is_some(), "it is prepared again");
    assert!(world.disabled("import-apply"));
}

#[test]
fn an_expired_plan_is_prepared_again_instead_of_imported() {
    let mut shown = found(vec![version("review", true)]);
    shown.plan.expires_at = 0;
    let mut world = world(&shown, &[]);
    open(&mut world, shown);
    world.rt.click("import-apply");
    world.frame();
    assert!(world.shows(DIALOG));
    assert_eq!(world.rt.state.gate.change, None, "nothing is imported");
    assert!(world.shows("import-changed"));
    assert!(dialog(&world).pending.is_some());
}

#[test]
fn cancel_escape_and_close_import_nothing() {
    let shown = found(vec![version("review", true)]);
    let mut world = world(&shown, &[]);
    let leave: [fn(&mut crate::testing::World); 3] = [
        |world| world.rt.click("import-cancel"),
        |world| world.press(Key::Escape),
        |world| world.rt.click_by_role_in(DIALOG, "button", "Close"),
    ];
    for leave in leave {
        open(&mut world, shown.clone());
        leave(&mut world);
        world.frame();
        assert!(!world.shows(DIALOG));
        assert_eq!(world.rt.state.gate.change, None, "nothing is imported");
        assert_eq!(world.rt.presented_focus_key(), Some("library-scan"));
    }
}

#[test]
fn a_row_with_versions_plans_the_one_chosen() {
    let first = version("review", true);
    let mut second = version("review", false);
    second.preferred = false;
    let shown = found(vec![first.clone(), second.clone()]);
    let mut world = world(&shown, &[]);
    let mut planned = shown.clone();
    planned
        .plan
        .items
        .retain(|item| item.candidate_id == first.id);
    planned.plan.items[0].replaces = vec![format!("{HOME}/code/web/.agents/skills")];
    open(&mut world, planned);
    assert_eq!(
        name_of(&world, "import-versions-toggle-review").as_deref(),
        Some("2 versions")
    );
    world.rt.click("import-versions-toggle-review");
    world.frame();
    let (first_radio, second_radio) = (
        format!("import-version-{}", first.id),
        format!("import-version-{}", second.id),
    );

    // Both read "Modified at an unknown time", so their descriptions tell them apart.
    assert_eq!(
        name_of(&world, &first_radio),
        name_of(&world, &second_radio)
    );
    let snapshot = &world.rt.state.snapshot;
    let (here, there) = (
        location_label(&first.locations[0], snapshot),
        location_label(&second.locations[0], snapshot),
    );
    let first_reads = description_of(&world, &first_radio).unwrap_or_default();
    let second_reads = description_of(&world, &second_radio).unwrap_or_default();
    assert!(
        first_reads.starts_with(&format!("{here}.")),
        "{first_reads}"
    );
    assert!(
        second_reads.starts_with(&format!("{there}.")),
        "{second_reads}"
    );
    assert!(
        first_reads.contains("1 files · 10 bytes. Replaces the copy in "),
        "the planned version reads what it replaces: {first_reads}"
    );
    assert!(!second_reads.contains("Replaces"), "{second_reads}");

    world.rt.click(&second_radio);
    world.frame();
    assert!(
        world.shows("import-choosing-review"),
        "the row shows it is planning"
    );
    assert!(world.disabled(&second_radio), "the versions wait meanwhile");

    let Some((_, attempt)) = dialog(&world).choosing.clone() else {
        panic!("the version is being planned");
    };
    let mut plan = shown.plan.clone();
    plan.items.retain(|item| item.candidate_id == second.id);
    world
        .rt
        .update(move |s, _| version_planned(s, attempt, Ok(plan)));
    world.frame();
    assert!(!world.shows("import-choosing-review"));
    assert!(world.has_state(&second_radio, "checked"));
    assert_eq!(
        dialog(&world).choices.get("review"),
        Some(&CandidateId(second.id.0.clone()))
    );

    world.rt.click(&format!("import-version-{}", first.id));
    let Some((_, attempt)) = dialog(&world).choosing.clone() else {
        panic!("the version is being planned");
    };
    let refused = AppError::stale("Import plan is unavailable. Prepare it again.");
    world
        .rt
        .update(move |s, _| version_planned(s, attempt, Err(refused)));
    world.frame();
    assert!(
        dialog(&world).pending.is_some(),
        "a stale plan prepares the list again"
    );
    assert!(matches!(dialog(&world).phase, Phase::Ready(_)));
}
