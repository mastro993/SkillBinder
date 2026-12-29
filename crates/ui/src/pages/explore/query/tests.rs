//! The queries on a small catalog, whose builders the submodules' tests share.

mod skills_sh;

use super::*;
use crate::snapshot_query::fixture::Fixture;
use skillbinder_design::icons::{GITHUB, LOCK};
use skillbinder_proto::{
    InstallAllOutcome, InstallState, Repository, RepositoryId, SkillSource, install_key,
    normalized_url,
};

fn creator(id: &str, name: &str) -> Creator {
    Creator {
        id: id.to_owned(),
        name: name.to_owned(),
        avatar: None,
    }
}

pub(super) fn skill(slug: &str, creator: &str, description: &str, installs: u64) -> CatalogSkill {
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
pub(super) fn catalog() -> Catalog {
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

#[test]
fn trending_takes_the_six_most_installed_and_creators_rank_by_their_installs() {
    let catalog = catalog();
    assert_eq!(trending(&catalog).len(), 5);
    let ranked: Vec<_> = popular_creators(&catalog)
        .iter()
        .map(|ranked| (ranked.creator.id.as_str(), ranked.skills, ranked.installs))
        .collect();
    assert_eq!(
        ranked,
        [
            ("lumen", 2, 50_300),
            ("northwind", 2, 20_700),
            ("quill", 1, 1_200)
        ]
    );
}

/// Your repository `id` at `url`, listing each of `slugs` under `skills/`.
pub(super) fn repository(id: &str, url: &str, slugs: &[&str]) -> Repository {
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

fn chip_names(chips: &[(Chip<'_>, usize)]) -> Vec<(String, usize)> {
    chips
        .iter()
        .map(|(chip, n)| {
            let name = match chip {
                Chip::Creator(creator) => creator.id.clone(),
                Chip::Repository(repository) => owner_repo(&repository.url),
            };
            (name, *n)
        })
        .collect()
}

#[test]
fn search_matches_name_description_creator_and_repository() {
    let catalog = catalog();
    let local = Local {
        catalog: &catalog,
        repositories: &[],
    };
    assert_eq!(
        slugs(&local.results("pdf", None)),
        ["pdf-tools", "pdf-merge", "export"]
    );
    assert_eq!(slugs(&local.results("quill & co", None)), ["essay-coach"]);
    assert_eq!(slugs(&local.results("lumen/skills", None)).len(), 2);
    assert!(local.results("nothing like this", None).is_empty());
    // The repository matches by `owner/repo`, never by its host or scheme.
    assert!(local.results("example.invalid", None).is_empty());
    assert!(local.results("https", None).is_empty());
    assert_eq!(
        chip_names(&local.chips("pdf", None)),
        [("northwind".to_owned(), 2), ("lumen".to_owned(), 1)]
    );
}

#[test]
fn a_picked_creator_narrows_the_results_and_keeps_its_chip() {
    let catalog = catalog();
    let local = Local {
        catalog: &catalog,
        repositories: &[],
    };
    let creator = |id: &str| Source::Creator(id.to_owned());
    assert_eq!(
        slugs(&local.results("pdf", Some(&creator("lumen")))),
        ["export"]
    );
    assert_eq!(
        slugs(&local.results("", Some(&creator("northwind")))),
        ["pdf-tools", "pdf-merge"]
    );
    assert_eq!(
        chip_names(&local.chips("pdf", Some(&creator("quill")))),
        [
            ("quill".to_owned(), 0),
            ("northwind".to_owned(), 2),
            ("lumen".to_owned(), 1)
        ]
    );
    assert_eq!(
        chip_names(&local.chips("", Some(&creator("quill")))),
        [
            ("lumen".to_owned(), 2),
            ("northwind".to_owned(), 2),
            ("quill".to_owned(), 1)
        ]
    );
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
    let repositories = [northwind.clone(), private.clone()];
    let local = Local {
        catalog: &catalog,
        repositories: &repositories,
    };
    assert_eq!(
        slugs(&local.results("pdf", None)),
        [
            "pdf-tools",
            "pdf-merge",
            "export",
            "alpha-pdf",
            "pdf-split",
            "zeta-pdf"
        ]
    );
    // The curated duplicate counts under its repository's chip too.
    assert_eq!(
        chip_names(&local.chips("pdf", None)),
        [
            ("northwind".to_owned(), 2),
            ("lumen".to_owned(), 1),
            ("northwind/skills".to_owned(), 2),
            ("acme/private".to_owned(), 2)
        ]
    );
    let picked = Source::Repository(private.id.clone());
    assert_eq!(
        slugs(&local.results("", Some(&picked))),
        ["alpha-pdf", "zeta-pdf"]
    );
    assert_eq!(local.repository_of(&private.skills[0]), Some(&private));
}

#[test]
fn install_all_counts_the_slugs_the_library_lacks_and_sums_up_once() {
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
    assert_eq!(summary(&outcome), "Installed 1");
    assert_eq!(toast(&outcome), "Installed 1 skill");
    outcome.installed.push(SkillId("pdf-tools".to_owned()));
    assert_eq!(toast(&outcome), "Installed 2 skills");
    outcome
        .failed
        .push(("blocked".to_owned(), InstallFailure::Blocked));
    assert_eq!(summary(&outcome), "Installed 2 · 1 failed");
    assert_eq!(toast(&outcome), "Installed 2 · 1 failed");
    assert_eq!(
        failures(&repository, &outcome),
        "Couldn't install blocked: it is blocked."
    );
}

#[test]
fn a_held_slug_is_in_library_and_new_only_from_the_same_source() {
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
    assert_eq!(new_in_library(&snapshot, &pdf), None, "not New");
    let library = snapshot.library.as_mut().unwrap_or_else(|| unreachable!());
    library.library.skills[0].new = true;
    assert_eq!(
        new_in_library(&snapshot, &pdf),
        Some(&SkillId("pdf-tools".to_owned()))
    );
    let mut moved = pdf.clone();
    moved.source.url = "git@git.example.invalid:northwind/skills.git".to_owned();
    assert_ne!(
        normalized_url(&moved.source.url),
        normalized_url(&pdf.source.url)
    );
    assert!(!in_library(&snapshot, &moved), "another source");
    assert_eq!(new_in_library(&snapshot, &moved), None);
    assert!(
        collides(&snapshot, &moved),
        "Install is refused, never renamed"
    );
    let docx = skill("docx", "northwind", "", 1);
    assert!(!in_library(&snapshot, &docx));
    assert!(!collides(&snapshot, &docx));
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

#[test]
fn only_an_ssh_repository_shows_a_padlock() {
    for (url, glyph) in [
        ("https://github.com/acme/skills", &GITHUB),
        ("git@github.com:acme/skills.git", &LOCK),
        ("ssh://git@example.com/skills.git", &LOCK),
    ] {
        assert!(std::ptr::eq(repository_glyph(url), glyph), "{url}");
    }
}

#[test]
fn a_slug_repeated_across_repositories_keys_its_elements_apart() {
    let northwind = skill("pdf", "northwind", "", 1);
    let quill = skill("pdf", "quill", "", 1);
    assert_ne!(Found::Skill(&northwind).key(), Found::Skill(&quill).key());
    let mut spelled = northwind.clone();
    spelled.source.url = "https://GIT.example.invalid/northwind/skills".to_owned();
    assert_eq!(Found::Skill(&spelled).key(), Found::Skill(&northwind).key());
}

#[test]
fn an_install_is_found_by_its_source_and_its_failure_reads_as_one_line() {
    let pdf = skill("pdf-tools", "northwind", "", 1);
    let mut snapshot = Fixture::new().build();
    assert!(!Found::Skill(&pdf).installing(&snapshot));
    let mut spelled = pdf.source.clone();
    spelled.path.push('/');
    snapshot
        .explore
        .installs
        .insert(install_key(&spelled), InstallState::Installing);
    assert!(Found::Skill(&pdf).installing(&snapshot));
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
        let failed = InstallState::Failed(failure);
        let key = install_key(&pdf.source);
        snapshot.explore.installs.insert(key, failed);
        let problem = Found::Skill(&pdf).problem(&snapshot);
        assert_eq!(problem.as_deref(), Some(line));
    }
}

#[test]
fn a_failed_install_drops_its_line_once_the_library_holds_the_slug() {
    let pdf = skill("pdf-tools", "northwind", "", 1);
    let mut snapshot = Fixture::new().skill("pdf-tools", "", None).build();
    let failed = InstallState::Failed(InstallFailure::Offline);
    let key = Found::Skill(&pdf).key();
    snapshot.explore.installs.insert(key, failed);
    assert_eq!(Found::Skill(&pdf).problem(&snapshot), None);
}
