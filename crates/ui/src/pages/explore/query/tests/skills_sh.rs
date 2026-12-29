use super::*;
use skillbinder_proto::{
    CatalogState, Resolution, SkillsShResult, SkillsShSearch, SkillsShState, result_key,
};

fn found_result(skill_id: &str, url: &str) -> SkillsShResult {
    SkillsShResult {
        skill_id: skill_id.to_owned(),
        key: skill_id.to_owned(),
        name: skill_id.to_owned(),
        url: url.to_owned(),
        installs: 10,
    }
}

#[test]
fn skills_sh_answers_only_the_search_shown_after_two_characters() {
    let catalog = catalog();
    let local = Local {
        catalog: &catalog,
        repositories: &[],
    };
    let mut snapshot = Fixture::new().build();
    snapshot.explore.state = CatalogState::Ready;
    assert_eq!(remote(&snapshot, local, "p"), Remote::Idle);
    // Until the pause ends and the request answers, it is on its way.
    assert_eq!(remote(&snapshot, local, "pdf"), Remote::Searching);
    snapshot.explore.skills_sh = SkillsShSearch {
        query: "pd".to_owned(),
        state: SkillsShState::Unavailable,
    };
    assert_eq!(remote(&snapshot, local, "pdf"), Remote::Searching);
    assert_eq!(remote(&snapshot, local, "pd"), Remote::Unavailable);
    snapshot.explore.skills_sh.state = SkillsShState::NeedsConnection;
    assert_eq!(remote(&snapshot, local, "pd"), Remote::NeedsConnection);
    // An offline catalog means skills.sh needs a connection too.
    snapshot.explore.skills_sh.state = SkillsShState::Results(Vec::new());
    snapshot.explore.state = CatalogState::Offline;
    assert_eq!(remote(&snapshot, local, "pd"), Remote::NeedsConnection);
    snapshot.explore.state = CatalogState::Ready;
    assert_eq!(remote(&snapshot, local, "pd").count(), Some(0));
}

#[test]
fn skills_sh_results_leave_out_skills_shown_locally_and_show_resolved_ones_as_skills() {
    let catalog = catalog();
    // One of your repositories lists the result skills.sh also has.
    let yours = found_result("pdf-notes", "https://git.example.invalid/acme/team.git");
    let repositories = [repository("team", &yours.url, &["pdf-notes"])];
    let local = Local {
        catalog: &catalog,
        repositories: &repositories,
    };
    let shown = found_result("pdf-tools", "https://git.example.invalid/northwind/skills/");
    let other = found_result("pdf-tools", "https://github.com/acme/skills.git");
    let renamed = found_result("merge", "https://git.example.invalid/northwind/skills.git");
    let mut snapshot = Fixture::new().build();
    snapshot.explore.state = CatalogState::Ready;
    snapshot.explore.skills_sh = SkillsShSearch {
        query: "pdf".to_owned(),
        state: SkillsShState::Results(vec![shown, other.clone(), renamed.clone(), yours]),
    };
    let Remote::Results(found) = remote(&snapshot, local, "pdf") else {
        panic!("no results");
    };
    assert_eq!(found, [Found::Result(&other), Found::Result(&renamed)]);

    // Once resolved, a result is its skill, and one the catalog shows is left out by its slug.
    let mut merge = skill("pdf-merge", "northwind", "", 0);
    merge.origin = CatalogOrigin::SkillsSh { installs: 10 };
    snapshot
        .explore
        .resolutions
        .insert(result_key(&renamed), Resolution::Resolved(Box::new(merge)));
    let mut resolved = skill("pdf-tools", "acme", "", 0);
    resolved.source.url = other.url.clone();
    snapshot.explore.resolutions.insert(
        result_key(&other),
        Resolution::Resolved(Box::new(resolved.clone())),
    );
    assert_eq!(
        remote(&snapshot, local, "pdf"),
        Remote::Results(vec![Found::Skill(&resolved)])
    );
}

#[test]
fn an_unresolved_result_is_in_library_from_its_repository_and_collides_from_another() {
    let result = found_result("pdf-tools", "https://github.com/acme/skills.git");
    let mut snapshot = Fixture::new().skill("pdf-tools", "", None).build();
    assert!(!result_in_library(&snapshot, &result));
    assert!(
        result_collides(&snapshot, &result),
        "a skill with no source"
    );
    let library = snapshot.library.as_mut().unwrap_or_else(|| unreachable!());
    library.library.skills[0].source = Some(SkillSource {
        url: "https://github.com/Acme/Skills".to_owned(),
        reference: None,
        path: "skills/pdf".to_owned(),
    });
    assert!(result_in_library(&snapshot, &result), "any folder of it");
    assert!(!result_collides(&snapshot, &result));
    let elsewhere = found_result("pdf-tools", "https://github.com/other/skills.git");
    assert!(result_collides(&snapshot, &elsewhere));
}

#[test]
fn a_result_with_no_folder_in_its_repository_says_so() {
    let result = found_result("pdf-forms", "https://github.com/acme/skills.git");
    let mut snapshot = Fixture::new().build();
    let found = Found::Result(&result);
    assert_eq!(found.problem(&snapshot), None);
    let key = result_key(&result);
    snapshot
        .explore
        .resolutions
        .insert(key, Resolution::NotFound);
    assert!(found.is_missing(&snapshot));
    assert_eq!(
        found.problem(&snapshot).as_deref(),
        Some("Couldn't find this skill in acme/skills")
    );
}
