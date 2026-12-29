//! The Import skills dialog headless (ADR 0046, layer 1). `crates/ui` writes no skill files, so a
//! fixture snapshot shows found skills and the dialog's preparation lands a fixture plan through
//! its own landing; the client's real answers are used where an empty engine gives them.
//! Onboarding's import step shares the fixtures, whose list it holds.

mod ignoring;
mod importing;
mod listing;
mod narrowed;

use super::{DialogState, ImportSkills, Phase, prepared};
use crate::snapshot_query::fixture::{Fixture, HOME};
use crate::testing::World;
use rune::rune_json::Value;
use skillbinder_proto::*;

/// Kit's key for the dialog's panel.
pub(crate) const DIALOG: &str = "import-skills-dialog";

/// A found version of `slug`, read by your agents when `global`, else by the workspace `web`.
pub(crate) fn version(slug: &str, global: bool) -> Candidate {
    let (path, global_agents, workspaces) = match global {
        true => (
            format!("{HOME}/.agents/skills/{slug}"),
            vec!["codex".to_owned()],
            Vec::new(),
        ),
        false => (
            format!("{HOME}/code/web/.agents/skills/{slug}"),
            Vec::new(),
            vec![WorkspaceId("web".to_owned())],
        ),
    };
    Candidate {
        id: CandidateId(format!("{slug}@{path}")),
        key: slug.to_owned(),
        preferred: true,
        matches_source: false,
        modified: None,
        skill_id: None,
        held: None,
        slug: slug.to_owned(),
        description: format!("About {slug}"),
        locations: vec![CandidateLocation {
            display_path: path,
            readers: Vec::new(),
            agents: Vec::new(),
            global_agents,
            workspaces,
        }],
        validation: ValidationStatus::Valid,
        messages: Vec::new(),
        total_bytes: 10,
        file_count: 1,
    }
}

/// `candidates` found, each importable one planned with its validation.
pub(crate) fn found(candidates: Vec<Candidate>) -> FoundImport {
    let items = candidates
        .iter()
        .filter(|candidate| {
            candidate.validation != ValidationStatus::Blocked && candidate.file_count > 0
        })
        .map(|candidate| ImportItem {
            candidate_id: candidate.id.clone(),
            skill_id: SkillId(candidate.slug.clone()),
            slug: candidate.slug.clone(),
            source: candidate.locations[0].display_path.clone(),
            destination: format!("skills/{}", candidate.slug),
            decision: ImportDecision::NewSkill,
            validation: candidate.validation,
            messages: Vec::new(),
            total_bytes: candidate.total_bytes,
            replaces: Vec::new(),
        })
        .collect();
    FoundImport {
        scan: ScanSnapshot {
            candidates,
            error: None,
        },
        plan: ImportPlan {
            id: PlanId("fixture".to_owned()),
            expires_at: u64::MAX,
            revision: String::new(),
            items,
        },
    }
}

/// The app with the workspace `web`, its last scan having found `found`'s skills, `ignored`
/// ignored.
fn world(found: &FoundImport, ignored: &[&str]) -> World {
    let mut snapshot = Fixture::new().workspace("web", &[".agents/skills"]).build();
    snapshot.scan = Some(found.scan.clone());
    snapshot.ignored = ignored
        .iter()
        .map(|slug| ((*slug).to_owned(), (*slug).to_owned()))
        .collect();
    World::showing(snapshot)
}

/// The open dialog's list, else onboarding's.
pub(crate) fn dialog(world: &World) -> &ImportSkills {
    let Some(window) = &world.rt.state.window else {
        panic!("a window shows");
    };
    match (&window.dialog, &window.onboarding.import) {
        (DialogState::ImportSkills(list), _) | (_, Some(list)) => list,
        _ => panic!("the Import skills dialog is open, or the import step shows"),
    }
}

/// Presses Scan for skills, which opens the dialog at once on Scanning….
fn scan(world: &mut World) {
    world.rt.click("library-scan");
    world.frame();
    assert!(world.shows(DIALOG));
    assert!(world.shows("import-scanning"), "it opens at once");
}

/// Lands the preparation the list waits for with `result`.
pub(crate) fn land(world: &mut World, result: AppResult<FoundImport>) {
    let Some(attempt) = dialog(world).pending else {
        panic!("the dialog waits for its preparation");
    };
    world.rt.update(move |s, _| prepared(s, attempt, result));
    world.frame();
}

/// The dialog open on `found`.
fn open(world: &mut World, found: FoundImport) {
    scan(world);
    land(world, Ok(found));
    assert!(matches!(dialog(world).phase, Phase::Ready(_)));
}

/// Whether the checkbox keyed `key` reads ticked, partly ticked, or neither.
pub(crate) fn check(world: &World, key: &str) -> &'static str {
    if world.has_state(key, "mixed") {
        "partly"
    } else if world.has_state(key, "checked") {
        "ticked"
    } else {
        "unticked"
    }
}

/// What assistive technology reads as the description of the element keyed `key`.
fn description_of(world: &World, key: &str) -> Option<String> {
    fn find(node: &Value, key: &str) -> Option<String> {
        if node["key"] == key {
            return node["description"].as_str().map(str::to_owned);
        }
        let children = node["children"].as_array()?;
        children.iter().find_map(|child| find(child, key))
    }
    find(&world.rt.accessibility_json(), key)
}
