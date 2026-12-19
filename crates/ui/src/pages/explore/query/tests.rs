use super::*;
use crate::snapshot_query::fixture::Fixture;
use skillbinder_proto::{
    InstallAllOutcome, Repository, RepositoryId, SkillId, SkillSource, SkillsShResult,
    normalized_url,
};

fn creator(id: &str, name: &str) -> Creator {
    Creator {
        id: id.to_owned(),
        name: name.to_owned(),
        avatar: None,
    }
}

fn skill(slug: &str, creator: &str, description: &str, installs: u64) -> CatalogSkill {
    CatalogSkill {
        slug: slug.to_owned(),
        key: slug.to_owned(),
        name: slug.to_owned(),
        description: description.to_owned(),
        origin: CatalogOrigin::Curated {
            creator: creator.to_owned(),
        },
        source: SkillSource {
            url: format!("https://git.example.invalid/{creator}/skills.git"),
            reference: None,
            path: format!("skills/{slug}"),
        },
        installs_week: installs,
    }
}

/// Northwind publishes two PDF skills; Lumen one popular design skill and one whose description
/// mentions PDF; Quill one quiet skill.
fn catalog() -> Catalog {
    Catalog {
        creators: vec![
            creator("northwind", "Northwind Labs"),
            creator("lumen", "Lumen Studio"),
            creator("quill", "Quill & Co"),
        ],
        skills: vec![
            skill("ui-review", "lumen", "Reviews interfaces.", 48_200),
            skill("pdf-tools", "northwind", "Fills forms.", 12_400),
            skill("pdf-merge", "northwind", "Merges files.", 8_300),
            skill("export", "lumen", "Exports a PDF report.", 2_100),
            skill("essay-coach", "quill", "Gives feedback.", 1_200),
        ],
    }
}

fn slugs(skills: &[&CatalogSkill]) -> Vec<String> {
    skills.iter().map(|skill| skill.slug.clone()).collect()
}

/// Your repository `id` at `url`, listing each of `slugs` under `skills/`.
fn repository(id: &str, url: &str, slugs: &[&str]) -> Repository {
    let id = RepositoryId(id.to_owned());
    Repository {
        skills: slugs
            .iter()
            .map(|slug| CatalogSkill {
                origin: CatalogOrigin::Repository { id: id.clone() },
                source: SkillSource {
                    url: url.to_owned(),
                    reference: None,
                    path: format!("skills/{slug}"),
                },
                installs_week: 0,
                ..skill(slug, "", "From a repository.", 0)
            })
            .collect(),
        id,
        url: url.to_owned(),
        listed_at: 0,
        added_at: 0,
    }
}

#[test]
fn search_matches_name_description_creator_and_repository() {
    let catalog = catalog();
    let local = Local {
        catalog: &catalog,
        repositories: &[],
    };
    assert_eq!(
        slugs(&local.results("pdf")),
        ["pdf-tools", "pdf-merge", "export"]
    );
    assert_eq!(slugs(&local.results("quill & co")), ["essay-coach"]);
    assert_eq!(slugs(&local.results("lumen/skills")).len(), 2);
    assert!(local.results("nothing like this").is_empty());
    // The repository matches by `owner/repo`, never by its host or scheme.
    assert!(local.results("example.invalid").is_empty());
    assert!(local.results("https").is_empty());
}

#[test]
fn your_repositories_follow_the_catalog_by_name_and_a_curated_skill_shows_once() {
    // Northwind's own repository also lists pdf-tools, which the catalog has.
    let northwind = repository(
        "northwind",
        "https://git.example.invalid/northwind/skills.git",
        &["pdf-tools", "pdf-split"],
    );
    let private = repository(
        "private",
        "git@git.example.invalid:acme/private.git",
        &["zeta-pdf", "alpha-pdf"],
    );
    let catalog = catalog();
    let repositories = [northwind, private];
    let local = Local {
        catalog: &catalog,
        repositories: &repositories,
    };
    assert_eq!(
        slugs(&local.results("pdf")),
        [
            "pdf-tools",
            "pdf-merge",
            "export",
            "alpha-pdf",
            "pdf-split",
            "zeta-pdf"
        ]
    );
}

#[test]
fn install_all_counts_the_slugs_the_library_lacks_and_its_toast_sums_up() {
    let repository = repository(
        "acme",
        "https://git.example.invalid/acme/skills.git",
        &["pdf-tools", "docx", "blocked"],
    );
    // The library holds pdf-tools from elsewhere, so Install all leaves it.
    let snapshot = Fixture::new().skill("pdf-tools", "", None).build();
    assert_eq!(installable(&snapshot, &repository), 2);

    let mut outcome = InstallAllOutcome {
        installed: vec![SkillId("docx".to_owned())],
        failed: Vec::new(),
    };
    assert_eq!(toast(&outcome), "Installed 1 skill");
    outcome.installed.push(SkillId("pdf-tools".to_owned()));
    assert_eq!(toast(&outcome), "Installed 2 skills");
    outcome
        .failed
        .push(("blocked".to_owned(), InstallFailure::Blocked));
    assert_eq!(toast(&outcome), "Installed 2 · 1 failed");
    assert_eq!(
        failures(&repository, &outcome),
        "Couldn't install blocked: it is blocked."
    );
}

#[test]
fn a_held_slug_is_in_library_only_from_the_same_source() {
    let pdf = skill("pdf-tools", "northwind", "", 1);
    let mut snapshot = Fixture::new().skill("pdf-tools", "", None).build();
    assert!(!in_library(&snapshot, &pdf), "a skill with no source");
    let library = snapshot.library.as_mut().unwrap_or_else(|| unreachable!());
    let held = &mut library.library.skills[0];
    held.source = Some(SkillSource {
        url: "https://git.example.invalid/northwind/skills".to_owned(),
        reference: Some("main".to_owned()),
        path: "skills/pdf-tools".to_owned(),
    });
    assert!(in_library(&snapshot, &pdf));
    assert!(!collides(&snapshot, &pdf));
    let mut moved = pdf.clone();
    moved.source.url = "git@git.example.invalid:northwind/skills.git".to_owned();
    assert_ne!(
        normalized_url(&moved.source.url),
        normalized_url(&pdf.source.url)
    );
    assert!(!in_library(&snapshot, &moved), "another source");
    assert!(
        collides(&snapshot, &moved),
        "Install is refused, never renamed"
    );
    let docx = skill("docx", "northwind", "", 1);
    assert!(!in_library(&snapshot, &docx));
    assert!(!collides(&snapshot, &docx));
}

#[test]
fn a_failed_install_reads_as_one_line() {
    let pdf = skill("pdf-tools", "northwind", "", 1);
    for (failure, line) in [
        (
            InstallFailure::Access,
            "Couldn't install. Check your access to northwind/skills.",
        ),
        (InstallFailure::Offline, "Couldn't install: no connection."),
        (
            InstallFailure::NotFound,
            "Couldn't find this skill in northwind/skills",
        ),
        (
            InstallFailure::Blocked,
            "Couldn't install pdf-tools: it is blocked.",
        ),
        (
            InstallFailure::Invalid,
            "Couldn't install pdf-tools: its SKILL.md metadata is invalid.",
        ),
        (
            InstallFailure::Empty,
            "Couldn't install pdf-tools: its folder has no files.",
        ),
    ] {
        assert_eq!(install_error(&pdf.slug, &pdf.source.url, &failure), line);
    }
}

#[test]
fn installs_read_as_a_short_gain_or_all_time_on_skills_sh_and_none_from_a_repository() {
    let label = |installs| installs_label(&skill("pdf", "northwind", "", installs));
    assert_eq!(label(0).as_deref(), Some("+0 this week"));
    assert_eq!(label(900).as_deref(), Some("+900 this week"));
    assert_eq!(label(1_000).as_deref(), Some("+1k this week"));
    assert_eq!(label(12_400).as_deref(), Some("+12.4k this week"));
    assert_eq!(label(48_249).as_deref(), Some("+48.2k this week"));
    assert_eq!(label(999_950).as_deref(), Some("+1M this week"));
    assert_eq!(label(2_350_000).as_deref(), Some("+2.4M this week"));
    let mut found = skill("pdf", "northwind", "", 0);
    found.origin = CatalogOrigin::SkillsSh { installs: 233_102 };
    assert_eq!(installs_label(&found).as_deref(), Some("233.1k installs"));
    // Your repositories have no install counts.
    found.origin = CatalogOrigin::Repository {
        id: RepositoryId("acme".to_owned()),
    };
    assert_eq!(installs_label(&found), None);
    assert_eq!(all_time_label(7), "7 installs");
}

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
