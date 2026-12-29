use super::*;
use crate::pages::explore::pick;
use crate::pages::explore::query::Source;

fn rows(world: &World) -> Vec<String> {
    let rows = world.keys("explore-result-").into_iter();
    let slug = |row: String| row.rsplit('/').next().map(str::to_owned);
    rows.filter_map(slug).collect()
}

fn count(world: &World, chip: &str) -> Option<String> {
    world.text_of(&format!("explore-chip-{chip}-count"))
}

#[test]
fn a_search_lists_local_matches_at_once_under_chips_that_narrow_them() {
    let mut world = explore(world());
    search(&mut world, "PDF");
    assert!(!world.shows("explore-sections"));
    assert_eq!(rows(&world), ["pdf-tools", "pdf-forms"]);
    assert_eq!(count(&world, "northwind").as_deref(), Some("1"));
    assert_eq!(count(&world, "repository-team").as_deref(), Some("1"));
    assert!(!world.shows("explore-chip-lumen"), "it has no match");
    let tag = format!("explore-source-{}", key("northwind", "pdf-tools"));
    assert_eq!(world.name_of(&tag).as_deref(), Some("Northwind Labs"));
    assert_eq!(world.help_of(&tag).as_deref(), Some("northwind/skills"));
    let tag = format!("explore-source-{}", key("acme", "pdf-forms"));
    assert_eq!(world.name_of(&tag).as_deref(), Some("acme/skills"));

    click(&mut world, "explore-chip-repository-team");
    assert_eq!(rows(&world), ["pdf-forms"]);
    assert!(world.has_state("explore-chip-repository-team", "checked"));
    assert!(!world.shows(&tag), "each row would repeat it");
    click(&mut world, "explore-chip-repository-team");
    assert_eq!(rows(&world), ["pdf-tools", "pdf-forms"], "picked again");
    click(&mut world, "explore-chip-northwind");
    click(&mut world, "explore-chip-all");
    assert_eq!(rows(&world).len(), 2);
}

#[test]
fn a_creator_narrows_the_page_under_a_header_whose_clear_button_returns() {
    let mut world = explore(world());
    click(&mut world, "explore-creator-quill");
    let title = |world: &World| world.text_of("explore-scope-title");
    assert_eq!(title(&world).as_deref(), Some("Quill & Co"));
    assert!(texts(&world).contains(&"3 skills".to_owned()));
    assert_eq!(rows(&world), ["essay-coach", "outline", "footnotes"]);
    assert!(!world.shows("explore-sections"));
    let clear = "explore-clear-filter";
    assert_eq!(world.name_of(clear).as_deref(), Some("Clear filter"));
    click(&mut world, clear);
    assert!(world.shows("explore-sections"));

    search(&mut world, "pdf");
    let tag = format!("explore-source-{}", key("northwind", "pdf-tools"));
    click(&mut world, &tag);
    assert_eq!(title(&world).as_deref(), Some("Northwind Labs"));
    assert!(
        !world.shows("skill-detail-dialog"),
        "the tag keeps its click"
    );
}

#[test]
fn a_repositorys_header_shows_its_url_and_install_all() {
    let mut world = explore(world());
    search(&mut world, "acme");
    click(&mut world, "explore-chip-repository-team");
    let title = world.text_of("explore-scope-title");
    assert_eq!(title.as_deref(), Some("acme/skills"));
    assert!(texts(&world).contains(&TEAM.to_owned()));
    let all = world.name_of("explore-install-all-team");
    assert_eq!(all.as_deref(), Some("Install all (2)"));
}

#[test]
fn a_search_with_no_match_offers_clear_search() {
    let mut world = explore(world());
    search(&mut world, "Zz");
    // skills.sh may still answer.
    assert!(!world.shows("explore-no-match"));
    let mut answered = super::world();
    answered.explore.skills_sh = skillbinder_proto::SkillsShSearch {
        query: "zz".to_owned(),
        state: skillbinder_proto::SkillsShState::Results(Vec::new()),
    };
    world.publish(answered);
    let title = world.text_of("explore-no-match-title");
    assert_eq!(title.as_deref(), Some("No skills match \"Zz\""));
    click(&mut world, "explore-clear-search");
    assert!(world.shows("explore-sections"));
}

#[test]
fn leaving_explore_clears_its_search_and_source() {
    let mut world = explore(world());
    search(&mut world, "pdf");
    click(&mut world, "explore-chip-northwind");
    click(&mut world, "nav-library");
    go(&mut world);
    assert!(world.shows("explore-sections"));
}

#[test]
fn picking_a_source_starts_the_page_at_its_top() {
    let mut snapshot = world();
    let slugs: Vec<String> = (0..60).map(|n| format!("skill-{n:02}")).collect();
    let slugs: Vec<&str> = slugs.iter().map(String::as_str).collect();
    snapshot.explore.repositories = Arc::new(vec![repository("team", TEAM, &slugs)]);
    let mut world = explore(snapshot);
    search(&mut world, "skill");
    let page = crate::shell::page_key(&Route::Explore);
    let offset = |world: &World| world.rt.scroll_offset_f64(&page).map(|(_, y)| y);
    let scrolled = page.clone();
    world.rt.update(move |_, tx| tx.scroll_page(scrolled, 2));
    world.frame();
    assert!(offset(&world) > Some(0.0), "it scrolled");
    let team = Some(Source::Repository(RepositoryId("team".to_owned())));
    world.rt.update(move |s, tx| pick(s, team, tx));
    world.frame();
    assert_eq!(offset(&world), Some(0.0));
}
