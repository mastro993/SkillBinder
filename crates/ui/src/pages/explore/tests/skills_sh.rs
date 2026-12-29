use super::*;
use skillbinder_engine::CatalogSource;
use skillbinder_proto::{Resolution, SkillsShResult, SkillsShSearch, SkillsShState, result_key};
use std::path::PathBuf;

const SEARCHING: &str = "explore-skills-sh-searching";

fn found(skill_id: &str, repository: &str) -> SkillsShResult {
    SkillsShResult {
        skill_id: skill_id.to_owned(),
        key: skill_id.to_owned(),
        name: skill_id.to_owned(),
        url: format!("https://github.com/{repository}.git"),
        installs: 233_102,
    }
}

/// skills.sh answered the search "pdf" with `state`.
fn answered(state: SkillsShState) -> AppSnapshot {
    let mut snapshot = world();
    snapshot.explore.skills_sh = SkillsShSearch {
        query: "pdf".to_owned(),
        state,
    };
    snapshot
}

/// The app on its own engine, whose catalog and skills.sh are the synthetic world's.
fn synthetic() -> World {
    World::configured(|config| {
        let catalog = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/synthetic/catalog"
        );
        config.catalog = CatalogSource::Directory(PathBuf::from(catalog));
    })
}

#[test]
fn skills_sh_is_asked_after_two_characters_and_a_pause_and_follows_the_local_results() {
    let mut world = synthetic();
    go(&mut world);
    world.until("the catalog loads", |rt| {
        rt.state.snapshot.explore.catalog.is_some()
    });
    let asked = |world: &World| {
        let search = world
            .rt
            .state
            .svc
            .client
            .snapshot()
            .explore
            .skills_sh
            .clone();
        (search.state != SkillsShState::Idle).then_some(search.query)
    };
    search(&mut world, "p");
    world.pass(0.5);
    assert_eq!(asked(&world), None, "one character asks nothing");
    assert!(!world.shows(SEARCHING));
    search(&mut world, "d");
    world.pass(0.2);
    search(&mut world, "f");
    let local = world.keys("explore-result-");
    assert!(!local.is_empty(), "the catalog's matches show at once");
    let line = world.text_of(SEARCHING);
    assert_eq!(line.as_deref(), Some("Searching skills.sh"));
    world.pass(0.25);
    assert_eq!(asked(&world), None, "each edit starts the pause again");
    world.pass(0.1);
    assert_eq!(asked(&world).as_deref(), Some("pdf"));
    world.until("skills.sh answers", |rt| {
        matches!(
            rt.state.snapshot.explore.skills_sh.state,
            SkillsShState::Results(_)
        )
    });
    world.frame();
    let all = world.keys("explore-result-");
    assert_eq!(all[..local.len()], local, "the local ones stay first");
    assert!(all.len() > local.len(), "skills.sh's follow");
    assert!(texts(&world).contains(&"skills.sh".to_owned()));
    assert!(!world.shows(SEARCHING));
}

#[test]
fn a_result_reads_its_source_and_all_time_installs_and_its_chip_narrows_to_it() {
    let result = found("pdf-notes", "someone/skills");
    let mut world = explore(answered(SkillsShState::Results(vec![result.clone()])));
    search(&mut world, "pdf");
    let row = format!("explore-result-{}", result_key(&result));
    assert_eq!(world.keys("explore-result-").last(), Some(&row));
    assert!(texts(&world).contains(&"233.1k installs".to_owned()));
    let tag = format!("explore-source-{}", result_key(&result));
    let tip = world.help_of(&tag);
    assert_eq!(tip.as_deref(), Some("someone/skills · skills.sh"));
    let chip = "explore-chip-skills-sh";
    let count = world.text_of("explore-chip-skills-sh-count");
    assert_eq!(count.as_deref(), Some("1"));
    click(&mut world, chip);
    assert_eq!(world.keys("explore-result-"), [row]);
    let title = world.text_of("explore-scope-title");
    assert_eq!(title.as_deref(), Some("skills.sh"));
    click(&mut world, "explore-chip-northwind");
    let left = format!("explore-result-{}", key("northwind", "pdf-tools"));
    assert_eq!(world.keys("explore-result-"), [left], "a creator's alone");
}

#[test]
fn the_chip_says_what_skills_sh_waits_on() {
    let mut world = explore(world());
    search(&mut world, "pdf");
    click(&mut world, "explore-chip-skills-sh");
    assert!(world.shows(SEARCHING));
    world.publish(answered(SkillsShState::NeedsConnection));
    let offline = world.text_of("explore-skills-sh-offline-title");
    assert_eq!(offline.as_deref(), Some("skills.sh needs a connection"));
    world.publish(answered(SkillsShState::Unavailable));
    let line = world.text_of("explore-skills-sh-unavailable");
    assert_eq!(line.as_deref(), Some("skills.sh unavailable"));
    click(&mut world, "explore-chip-all");
    assert!(!world.keys("explore-result-").is_empty(), "local ones stay");

    world.rt.click("explore-search");
    for _ in 0..3 {
        world.press(rune::Key::Backspace);
    }
    click(&mut world, "explore-creator-lumen");
    click(&mut world, "explore-chip-skills-sh");
    let ask = world.text_of("explore-skills-sh-search-title");
    assert_eq!(ask.as_deref(), Some("Search to find skills on skills.sh"));
}

#[test]
fn a_result_with_no_folder_says_so_and_cannot_be_installed() {
    let result = found("pdf-gone", "someone/skills");
    let mut snapshot = answered(SkillsShState::Results(vec![result.clone()]));
    let missing = result_key(&result);
    let resolutions = &mut snapshot.explore.resolutions;
    resolutions.insert(missing.clone(), Resolution::NotFound);
    let mut world = explore(snapshot);
    search(&mut world, "pdf");
    let line = "Couldn't find this skill in someone/skills";
    let shown = world.text_of(&format!("explore-install-error-{missing}"));
    assert_eq!(shown.as_deref(), Some(line));
    let install = format!("explore-install-{missing}");
    assert!(world.disabled(&install));
    assert_eq!(world.help_of(&install).as_deref(), Some(line));
}
