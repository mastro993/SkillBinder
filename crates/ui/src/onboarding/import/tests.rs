//! The import step (criterion 6): the summary's words, Review list over the step's own list, and
//! Import, Skip, and Continue into Library.

use super::summary::Summary;
use crate::activity::Activity;
use crate::dialogs::import_skills::tests::{DIALOG, check, found, land, version};
use crate::onboarding::tests::{at, heading, step};
use crate::snapshot_query::fixture::Fixture;
use crate::state::Change;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::OnboardingStep::{Agents, Import};
use skillbinder_proto::{
    AppError, AppSnapshot, Candidate, CandidateId, FoundImport, ScanSnapshot, SkillId,
};

const LINE: &str = "onboarding-import-line";
const SUMMARY: &str = "onboarding-summary-text";

/// Universal, Claude Code, and Cursor, all yours, at the import step.
fn steps() -> AppSnapshot {
    let shared = ".agents/skills";
    let fixture = Fixture::new()
        .agent("amp", "Amp", shared, shared, true)
        .agent(
            "claude-code",
            "Claude Code",
            ".claude/skills",
            ".claude/skills",
            true,
        )
        .agent("codex", "Codex", shared, shared, true)
        .agent("cursor", "Cursor", ".cursor/skills", ".cursor/skills", true);
    at(fixture, &[(Agents, true), (Import, false)])
}

/// A found version of `slug` in the global skill directory the agents `agents` read.
fn found_in(slug: &str, agents: &[&str]) -> Candidate {
    let mut found = version(slug, true);
    found.id = CandidateId(format!("{slug}@{}", agents.join("+")));
    found.locations[0].global_agents = agents.iter().map(|agent| (*agent).to_owned()).collect();
    found
}

fn summary(candidates: Vec<Candidate>, ignored: &[&str]) -> Summary {
    let mut snapshot = steps();
    let ignored = ignored.iter().map(|slug| (*slug).to_owned());
    snapshot.ignored = ignored.map(|slug| (slug.clone(), slug)).collect();
    let scan = ScanSnapshot {
        candidates,
        error: None,
    };
    Summary::of(&scan, &snapshot)
}

/// Three skills, `broken` with invalid metadata.
fn three() -> FoundImport {
    let mut broken = found_in("broken", &["cursor"]);
    broken.validation = skillbinder_proto::ValidationStatus::Invalid;
    found(vec![
        found_in("review", &["claude-code"]),
        found_in("pdf", &["codex"]),
        broken,
    ])
}

/// The step showing `found`.
fn showing(found: FoundImport) -> World {
    let mut world = World::showing(steps());
    world.frame();
    assert_eq!(world.text_of(LINE).as_deref(), Some("Scanning…"));
    assert!(world.disabled("onboarding-import"));
    land(&mut world, Ok(found));
    world
}

#[test]
fn the_summary_counts_each_found_skill_once_and_names_its_agents_in_section_order() {
    let mut held = found_in("held", &["cursor"]);
    held.held = Some(SkillId("held".to_owned()));
    let several = vec![
        found_in("review", &["claude-code"]),
        // Another version of the same skill, read by the universal agents.
        found_in("review", &["amp"]),
        found_in("pdf", &["claude-code"]),
        // Already in library, so not found for import.
        held,
    ];
    let cases = [
        (several, "2 skills found in Universal, Claude Code"),
        (
            vec![found_in("pdf", &["cursor"])],
            "1 skill found in Cursor",
        ),
        // Found only where no Agents row reads, such as through a link.
        (
            vec![found_in("linked", &[])],
            "1 skill found in your agents",
        ),
    ];
    for (candidates, text) in cases {
        assert_eq!(summary(candidates, &[]).text(), text);
    }
}

#[test]
fn the_summary_leaves_ignored_skills_out_and_names_their_agents_once_every_one_is_ignored() {
    let found = || {
        vec![
            found_in("review", &["claude-code"]),
            found_in("pdf", &["cursor"]),
            found_in("pdf", &["claude-code"]),
        ]
    };
    let some = summary(found(), &["pdf"]);
    assert!(some.offers());
    assert_eq!(some.text(), "1 skill found in Claude Code");
    let none = summary(found(), &["pdf", "review"]);
    assert!(!none.offers());
    assert_eq!(
        none.text(),
        "No new skills found in Claude Code, Cursor · 2 ignored"
    );
}

#[test]
fn found_skills_are_summed_up_and_import_counts_the_ticked_ones() {
    let world = showing(three());
    assert_eq!(heading(&world), step(2, 2, "Import your skills"));
    assert_eq!(
        world.text_of(SUMMARY).as_deref(),
        Some("3 skills found in Universal, Claude Code, Cursor")
    );
    assert_eq!(
        world.name_of("onboarding-import").as_deref(),
        Some("Import 2 skills"),
        "an invalid skill starts unticked"
    );
    assert!(!world.disabled("onboarding-import"));
}

#[test]
fn review_list_edits_the_steps_own_list_which_keeps_its_ticks_after_done_and_escape() {
    let mut world = showing(three());
    let leave: [fn(&mut World); 2] = [
        |world| world.rt.click("import-done"),
        |world| world.press(Key::Escape),
    ];
    for (leave, label) in leave.into_iter().zip(["Import 1 skill", "Import 2 skills"]) {
        world.rt.click("onboarding-review");
        world.frame();
        assert!(world.shows(DIALOG));
        assert!(!world.shows("import-group-0"), "your agents are one place");
        assert!(!world.shows("import-cancel") && !world.shows("import-apply"));
        assert_eq!(world.name_of("import-done").as_deref(), Some("Done"));
        world.rt.click("import-check-pdf");
        world.frame();
        leave(&mut world);
        world.frame();
        assert!(!world.shows(DIALOG));
        assert_eq!(world.name_of("onboarding-import").as_deref(), Some(label));
        assert_eq!(world.rt.state.gate.change, None, "nothing is imported");
        assert_eq!(world.rt.presented_focus_key(), Some("onboarding-review"));
    }
    world.rt.click("onboarding-review");
    world.frame();
    assert_eq!(check(&world, "import-check-pdf"), "ticked");
}

#[test]
fn import_runs_under_the_strip_and_a_refused_list_is_prepared_again() {
    let mut world = showing(three());
    world.rt.click("onboarding-import");
    world.frame();
    assert_eq!(
        world.rt.state.gate.change,
        Some(Change::Running(Activity::Importing { skills: 2 }))
    );
    world.until("the import returns", |rt| {
        !matches!(rt.state.gate.change, Some(Change::Running(_)))
    });

    let mut world = showing(three());
    let stale = AppError::stale("Import plan is unavailable. Prepare it again.");
    world.rt.update(move |s, _| super::imported(s, Err(stale)));
    world.frame();
    assert_eq!(
        world.text_of("import-changed").as_deref(),
        Some("The list changed since the scan. Check it and import again.")
    );
    assert!(world.disabled("onboarding-import"), "it is prepared again");
    land(&mut world, Ok(three()));
    assert_eq!(
        world.name_of("onboarding-import").as_deref(),
        Some("Import 2 skills"),
        "with its ticks"
    );
}

#[test]
fn a_failed_scan_says_why_with_retry_and_skip() {
    let mut world = World::showing(steps());
    world.frame();
    land(&mut world, Err(AppError::validation("No access.")));
    assert_eq!(
        world.text_of(LINE).as_deref(),
        Some("Couldn't scan: No access.")
    );
    assert!(world.shows("onboarding-skip"));
    world.rt.click("onboarding-retry");
    world.frame();
    assert_eq!(world.text_of(LINE).as_deref(), Some("Scanning…"));
}

#[test]
fn skip_and_continue_with_every_skill_ignored_finish_importing_nothing() {
    let mut ignoring = steps();
    ignoring.ignored = ["review", "pdf", "broken"]
        .map(|slug| (slug.to_owned(), slug.to_owned()))
        .into();
    let mut world = showing(three());
    world.publish(ignoring);
    assert_eq!(
        world.text_of(SUMMARY).as_deref(),
        Some("No new skills found in Universal, Claude Code, Cursor · 3 ignored")
    );
    assert!(!world.shows("onboarding-import"));
    assert!(world.shows("onboarding-next"));
    world.rt.click("onboarding-skip");
    world.frame();
    assert_eq!(world.rt.state.gate.change, None, "nothing is imported");
    world.until("onboarding finishes", |rt| rt.state.gate.attempt.is_none());
    world.publish(Fixture::new().build());
    assert!(world.shows("library"));
    let window = world.rt.state.window.as_ref();
    assert!(window.is_some_and(|window| window.onboarding.import.is_none()));
}
