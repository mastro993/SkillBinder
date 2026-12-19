use super::{Place, default_ticks, groups, rows, selection};
use skillbinder_proto::*;
use std::collections::{BTreeMap, BTreeSet};

/// A found version of `slug` at `path`, read by your agents when `global`, else by `workspace`.
fn version(slug: &str, path: &str, global: bool, workspace: &str) -> Candidate {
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
            display_path: path.to_owned(),
            readers: Vec::new(),
            agents: Vec::new(),
            global_agents: if global {
                vec!["codex".to_owned()]
            } else {
                Vec::new()
            },
            workspaces: if global {
                Vec::new()
            } else {
                vec![WorkspaceId(workspace.to_owned())]
            },
        }],
        validation: ValidationStatus::Valid,
        messages: Vec::new(),
        total_bytes: 1,
        file_count: 1,
    }
}

fn item(candidate: &Candidate, validation: ValidationStatus) -> ImportItem {
    ImportItem {
        candidate_id: candidate.id.clone(),
        skill_id: SkillId(candidate.slug.clone()),
        slug: candidate.slug.clone(),
        source: candidate.locations[0].display_path.clone(),
        destination: format!("skills/{}", candidate.slug),
        decision: ImportDecision::NewSkill,
        validation,
        messages: Vec::new(),
        total_bytes: 1,
        replaces: Vec::new(),
    }
}

fn found(candidates: Vec<Candidate>, items: Vec<ImportItem>) -> FoundImport {
    FoundImport {
        scan: ScanSnapshot {
            candidates,
            error: None,
        },
        plan: ImportPlan {
            id: PlanId("plan".to_owned()),
            expires_at: 0,
            revision: String::new(),
            items,
        },
    }
}

fn workspace(id: &str, position: u32) -> Workspace {
    Workspace {
        id: WorkspaceId(id.to_owned()),
        name: id.to_owned(),
        path: format!("/w/{id}"),
        position,
        missing: false,
        color: None,
        icon: None,
        image: None,
        dirs: BTreeSet::new(),
        paths: BTreeMap::new(),
        skills: BTreeMap::new(),
        overlaps: BTreeMap::new(),
    }
}

/// The ignored skills `slugs`, each its own key.
fn ignoring(slugs: &[&str]) -> BTreeMap<String, String> {
    slugs
        .iter()
        .map(|slug| ((*slug).to_owned(), (*slug).to_owned()))
        .collect()
}

fn keys(ticked: &BTreeSet<String>) -> Vec<&str> {
    ticked.iter().map(String::as_str).collect()
}

#[test]
fn rows_group_under_your_agents_then_each_workspace_in_sidebar_order() {
    let api = version("api-lint", "/w/api/.agents/skills/api-lint", false, "api");
    let web = version("web-lint", "/w/web/.agents/skills/web-lint", false, "web");
    let global = version("review", "/h/.agents/skills/review", true, "");
    // Found in a workspace and in your agents: listed once, under its first location's place.
    let shared = version("shared", "/w/api/.agents/skills/shared", false, "api");
    let mut again = version("shared", "/h/.agents/skills/shared", true, "");
    again.id = CandidateId("shared-again".to_owned());
    let candidates = vec![api, web, global, shared, again];
    let found = found(candidates, Vec::new());
    let workspaces = [workspace("api", 1), workspace("web", 0)];

    let groups = groups(&found, &workspaces, &BTreeMap::new());

    let listed: Vec<(Place, Vec<&str>)> = groups
        .iter()
        .map(|group| {
            let keys = group.rows.iter().map(|row| row.key()).collect();
            (group.place.clone(), keys)
        })
        .collect();
    let workspace = |id: &str| Place::Workspace(WorkspaceId(id.to_owned()));
    assert_eq!(
        listed,
        [
            (Place::Agents, vec!["review"]),
            (workspace("web"), vec!["web-lint"]),
            (workspace("api"), vec!["api-lint", "shared"]),
        ]
    );
}

#[test]
fn ignored_skills_are_never_grouped_ticked_or_imported() {
    let review = version("review", "/h/.agents/skills/review", true, "");
    let storybook = version("storybook", "/w/web/.agents/skills/storybook", false, "web");
    let tdd = version("tdd", "/w/web/.agents/skills/tdd", false, "web");
    let mut held = version("held", "/h/.agents/skills/held", true, "");
    held.held = Some(SkillId("held".to_owned()));
    let items = [&review, &storybook, &tdd]
        .map(|candidate| item(candidate, ValidationStatus::Valid))
        .to_vec();
    let found = found(vec![review, storybook, tdd, held], items);
    let workspaces = [workspace("web", 0)];
    let ignored = ignoring(&["storybook"]);

    let offered = groups(&found, &workspaces, &ignored);
    let listed: Vec<&str> = rows(&offered).map(|row| row.key()).collect();
    assert_eq!(listed, ["review", "tdd"]);
    assert_eq!(keys(&default_ticks(&offered)), ["review", "tdd"]);
    let stale = ["storybook".to_owned()].into();
    assert!(
        selection(&offered, &stale).ids.is_empty(),
        "a tick never imports it"
    );
    let every = ignoring(&["review", "storybook", "tdd", "gone"]);
    assert!(groups(&found, &workspaces, &every).is_empty());
}

#[test]
fn every_importable_valid_skill_starts_ticked_and_others_start_unticked() {
    let valid = version("valid", "/h/.agents/skills/valid", true, "");
    let invalid = version("invalid", "/h/.agents/skills/invalid", true, "");
    let blocked = version("blocked", "/h/.agents/skills/blocked", true, "");
    let items = vec![
        item(&valid, ValidationStatus::Valid),
        item(&invalid, ValidationStatus::Invalid),
    ];
    let found = found(vec![valid, invalid, blocked], items);
    let groups = groups(&found, &[], &BTreeMap::new());

    assert_eq!(keys(&default_ticks(&groups)), ["valid"]);
}

#[test]
fn ticks_start_at_one_import_and_a_selection_over_it_is_refused() {
    let candidates: Vec<Candidate> = (0..502)
        .map(|n| version(&format!("s{n:03}"), &format!("/h/s{n:03}"), true, ""))
        .collect();
    let mut items: Vec<ImportItem> = candidates
        .iter()
        .map(|candidate| item(candidate, ValidationStatus::Valid))
        .collect();
    items[0].validation = ValidationStatus::Invalid;
    let found = found(candidates, items);
    let groups = groups(&found, &[], &BTreeMap::new());

    let mut ticked = default_ticks(&groups);
    assert_eq!(ticked.len(), 500, "the first 500 valid ones");
    assert!(!ticked.contains("s000") && ticked.contains("s500"));
    let selected = selection(&groups, &ticked);
    assert!(!selected.over() && !selected.invalid);

    ticked.insert("s000".to_owned());
    let over = selection(&groups, &ticked);
    assert!(over.over() && over.invalid);
}
