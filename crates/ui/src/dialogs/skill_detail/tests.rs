//! The detail dialog headless (ADR 0046, layer 1). The world's engine has no Git, so a preview
//! arrives with a published snapshot.

use super::{Offer, open};
use crate::pages::explore::tests::{click, curated, explore, go, key, world};
use crate::state::State;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::{
    AppSnapshot, CatalogPreview, FrontMatterField, FrontMatterValue, InstallFailure, InstallState,
    Preview, PreviewState, Resolution, SkillsShResult, SkillsShSearch, SkillsShState, result_key,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

const DIALOG: &str = "skill-detail-dialog";
const SKILL_MD: &str = "\
---
name: pdf-tools
license: MIT
---

# Filling forms

See [the guide](https://example.com/guide).

![A form](https://example.com/form.png)
";

fn card() -> String {
    format!("explore-card-{}", key("northwind", "pdf-tools"))
}

/// The world with pdf-tools' preview at `state`.
fn previewing(state: PreviewState) -> AppSnapshot {
    let mut snapshot = world();
    snapshot.explore.preview = Some(Preview {
        source: curated("pdf-tools", "northwind", 0).source,
        state,
    });
    snapshot
}

fn loaded() -> PreviewState {
    let files = ["SKILL.md", "scripts/fill.py", "scripts/lib/read.py"];
    let field = |key: &str, value| FrontMatterField {
        key: key.to_owned(),
        value,
    };
    let tools = ["Read", "Bash(git:*)"].map(str::to_owned).to_vec();
    PreviewState::Loaded(Arc::new(CatalogPreview {
        files: files.map(str::to_owned).to_vec(),
        skill_md: SKILL_MD.to_owned(),
        front_matter: vec![
            field("license", FrontMatterValue::Text("MIT".to_owned())),
            field("allowed-tools", FrontMatterValue::List(tools)),
        ],
    }))
}

/// pdf-tools' dialog, opened from its card, with its preview at `state`.
fn opened(state: PreviewState) -> World {
    let mut world = explore(world());
    click(&mut world, &card());
    world.publish(previewing(state));
    world.frame();
    world
}

fn shows_line(world: &World, line: &str) -> bool {
    let elements = world.rt.elements();
    let read = |e: &rune::ElementInfo| {
        e.text.as_deref() == Some(line) || e.accessible_name.as_deref() == Some(line)
    };
    elements.iter().any(read)
}

#[test]
fn a_card_opens_the_dialog_loading_and_escape_returns_the_focus() {
    let mut world = explore(world());
    click(&mut world, &card());
    assert_eq!(world.name_of(DIALOG).as_deref(), Some("pdf-tools"));
    assert!(world.focus_within("close"), "not Install");
    let loading = world.name_of("explore-detail-loading");
    assert_eq!(loading.as_deref(), Some("Loading SKILL.md"));
    assert!(world.shows("explore-detail-files"));
    assert!(world.rt.state.preview.open);
    world.press(Key::Escape);
    world.pass(0.5);
    assert!(!world.shows(DIALOG));
    assert!(world.focus_within(&card()));
    assert!(!world.rt.state.preview.open, "its preview is dropped");
}

#[test]
fn it_shows_the_facts_the_files_and_the_skill_file() {
    let mut world = opened(loaded());
    let description = world.text_of("explore-detail-description");
    assert_eq!(description.as_deref(), Some("The pdf-tools skill."));
    let creator = world.name_of("explore-detail-creator");
    assert_eq!(creator.as_deref(), Some("Northwind Labs"));
    let repository = "explore-detail-repository";
    let name = world.name_of(repository);
    assert_eq!(name.as_deref(), Some("northwind/skills"));
    let help = world.help_of(repository);
    assert_eq!(help.as_deref(), Some("Open in browser"));
    for line in [
        "+12.4k this week",
        "Filling forms",
        "A form",
        "License",
        "MIT",
        "Allowed tools",
        "Bash(git:*)",
    ] {
        assert!(shows_line(&world, line), "{line}");
    }
    assert!(!shows_line(&world, "license: MIT"), "Details lists it");
    let install = format!("explore-install-{}", key("northwind", "pdf-tools"));
    let header = world.keys(&install).len();
    assert_eq!(header, 2, "one on the card, one in the header");

    click(&mut world, repository);
    click(&mut world, "https://example.com/guide");
    assert_eq!(
        world.rt.take_url_requests(),
        [
            "https://github.com/northwind/skills/tree/HEAD/skills/pdf-tools",
            "https://example.com/guide",
        ]
    );
}

#[test]
fn folders_come_first_and_expand_in_the_file_tree() {
    let mut world = opened(loaded());
    let rows = |world: &World| {
        let elements = world.rt.elements().into_iter();
        let rows = elements.filter(|e| e.role == "treeitem");
        rows.filter_map(|e| e.accessible_name).collect::<Vec<_>>()
    };
    assert_eq!(rows(&world), ["scripts", "SKILL.md"]);
    click(&mut world, "scripts");
    world.pass(0.5);
    assert_eq!(rows(&world), ["scripts", "lib", "fill.py", "SKILL.md"]);
}

#[test]
fn a_failed_preview_offers_retry_and_a_missing_folder_does_not() {
    let world = opened(PreviewState::Failed);
    let line = world.text_of("explore-detail-failed");
    assert_eq!(line.as_deref(), Some("Couldn't load SKILL.md"));
    assert!(world.shows("explore-detail-retry"));
    assert!(!world.shows("explore-detail-files"));

    let world = opened(PreviewState::NotFound);
    let line = world.text_of("explore-detail-not-found");
    let missing = "Couldn't find this skill in northwind/skills";
    assert_eq!(line.as_deref(), Some(missing));
    assert!(!world.shows("explore-detail-retry"));
}

#[test]
fn without_git_it_shows_the_facts_and_offers_install_git() {
    let mut world = opened(PreviewState::NeedsGit);
    let mut bare = previewing(PreviewState::NeedsGit);
    bare.bootstrap.git_version = None;
    world.publish(bare);
    let line = world.text_of("explore-detail-needs-git");
    assert_eq!(line.as_deref(), Some("Preview needs Git"));
    assert!(world.shows("explore-detail-install-git"));
    assert!(world.shows("explore-detail-about"));
    assert!(!world.shows("explore-detail-files"));
}

#[test]
fn git_found_while_the_dialog_is_open_loads_its_preview() {
    let mut world = opened(PreviewState::NeedsGit);
    let mut bare = previewing(PreviewState::NeedsGit);
    bare.bootstrap.git_version = None;
    world.publish(bare);
    // The world's engine has no Git either, and its work runs only while the test waits.
    let deadline = Instant::now() + Duration::from_secs(20);
    while world.engine_preview() != Some(PreviewState::NeedsGit) {
        assert!(Instant::now() < deadline, "the first preview ends");
        world.block_on(async { tokio::time::sleep(Duration::from_millis(5)).await });
    }

    world.publish(previewing(PreviewState::NeedsGit));
    world.frame();
    assert_eq!(world.engine_preview(), Some(PreviewState::Loading));
}

#[test]
fn a_failed_install_shows_its_line_under_the_description() {
    let mut world = opened(loaded());
    let mut failed = previewing(loaded());
    let install = key("northwind", "pdf-tools");
    let failure = InstallState::Failed(InstallFailure::Offline);
    failed.explore.installs.insert(install.clone(), failure);
    world.publish(failed);
    let lines = world.keys(&format!("explore-install-error-{install}"));
    assert_eq!(lines.len(), 2, "on the card too");
    assert!(shows_line(&world, "Couldn't install: no connection."));
}

#[test]
fn the_creator_closes_the_dialog_and_narrows_explore() {
    let mut world = opened(loaded());
    click(&mut world, "explore-detail-creator");
    world.pass(0.5);
    assert!(!world.shows(DIALOG));
    let title = world.text_of("explore-scope-title");
    assert_eq!(title.as_deref(), Some("Northwind Labs"));
}

#[test]
fn leaving_explore_closes_it() {
    let mut world = opened(loaded());
    world.rt.update(|s: &mut State, _| {
        s.navigate(|nav| nav.go(crate::state::Route::Library));
    });
    world.pass(0.5);
    go(&mut world);
    assert!(!world.shows(DIALOG));
}

fn result() -> SkillsShResult {
    SkillsShResult {
        skill_id: "pdf-notes".to_owned(),
        key: "pdf-notes".to_owned(),
        name: "pdf-notes".to_owned(),
        url: "https://github.com/someone/skills.git".to_owned(),
        installs: 7,
    }
}

/// skills.sh's result listed, with its folder at `resolution`.
fn listed(resolution: Resolution) -> AppSnapshot {
    let mut snapshot = world();
    let explore = &mut snapshot.explore;
    explore.skills_sh = SkillsShSearch {
        query: "pdf".to_owned(),
        state: SkillsShState::Results(vec![result()]),
    };
    let key = result_key(&result());
    explore.resolutions.insert(key, resolution);
    snapshot
}

#[test]
fn a_skills_sh_result_shows_its_skill_once_its_folder_is_found() {
    let mut world = explore(listed(Resolution::Resolving));
    world.rt.update(|s, tx| {
        let opener = format!("explore-result-{}", result_key(&result()));
        open(s, Offer::SkillsSh(result()), opener, tx);
    });
    world.frame();
    assert_eq!(world.name_of(DIALOG).as_deref(), Some("pdf-notes"));
    assert!(world.shows("explore-detail-loading"));
    assert!(shows_line(&world, "7 installs"));
    assert!(!world.shows("explore-detail-description"));

    world.publish(listed(Resolution::Failed));
    assert!(world.shows("explore-detail-retry"));
    world.publish(listed(Resolution::NotFound));
    let missing = "Couldn't find this skill in someone/skills";
    let line = world.text_of("explore-detail-not-found");
    assert_eq!(line.as_deref(), Some(missing));

    let mut skill = curated("pdf-notes", "someone", 0);
    skill.origin = skillbinder_proto::CatalogOrigin::SkillsSh { installs: 7 };
    world.publish(listed(Resolution::Resolved(Box::new(skill))));
    let description = world.text_of("explore-detail-description");
    assert_eq!(description.as_deref(), Some("The pdf-notes skill."));
    assert!(world.shows("explore-detail-loading"), "its preview loads");
}
