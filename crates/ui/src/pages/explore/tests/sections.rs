use super::*;

#[test]
fn a_catalog_shows_trending_popular_creators_and_your_repositories() {
    let world = explore(world());
    let texts = texts(&world);
    let sections = ["Trending", "Popular creators", "Your repositories"];
    let at = |text: &str| texts.iter().position(|shown| shown == text);
    let places: Vec<_> = sections.iter().map(|name| at(name)).collect();
    assert!(places.iter().all(Option::is_some), "{texts:?}");
    assert!(places.is_sorted(), "in this order");
    let cards = world.keys("explore-card-");
    let trending = [
        ("lumen", "ui-review"),
        ("northwind", "pdf-tools"),
        ("northwind", "docx"),
        ("lumen", "lint"),
        ("quill", "essay-coach"),
        ("quill", "outline"),
    ];
    let trending = trending.map(|(owner, slug)| format!("explore-card-{}", key(owner, slug)));
    assert_eq!(cards, trending, "six at most, most installs first");
    assert!(texts.contains(&"+12.4k this week".to_owned()));
    let creators = world.keys("explore-creator-");
    let ranked = ["lumen", "northwind", "quill"].map(|id| format!("explore-creator-{id}"));
    assert_eq!(creators, ranked);
    assert!(texts.contains(&"3 skills".to_owned()), "Quill's count");
    let installs = format!("explore-installs-{}", key("lumen", "ui-review"));
    let tip = world.help_of(&installs);
    assert_eq!(tip.as_deref(), Some("Installs over the last 7 days"));
}

#[test]
fn the_first_load_shows_skeletons_and_an_unreachable_catalog_offers_retry() {
    let mut loading = world();
    loading.explore.catalog = None;
    loading.explore.state = CatalogState::Loading;
    let mut world = explore(loading.clone());
    assert_eq!(world.keys("explore-skeleton-card-").len(), 6);
    assert_eq!(world.keys("explore-skeleton-chip-").len(), 4);
    assert!(!world.shows("explore-catalog-line"));

    for state in [CatalogState::Offline, CatalogState::Unavailable] {
        let mut gone = loading.clone();
        gone.explore.state = state;
        world.publish(gone);
        let title = world.text_of("explore-unreachable-title");
        assert_eq!(title.as_deref(), Some("Couldn't load the catalog"));
        assert!(world.shows("explore-retry"));
        assert!(!world.shows("explore-trending"));
        assert!(!world.shows("explore-catalog-line"), "one line says it");
        assert!(
            world.shows("explore-repository-team"),
            "kept on this device"
        );
    }
    let mut outdated = loading;
    outdated.explore.state = CatalogState::Outdated;
    world.publish(outdated);
    assert!(!world.shows("explore-unreachable"));
    assert_eq!(
        world.text_of("explore-catalog-line").as_deref(),
        Some("Update SkillBinder to see the latest catalog")
    );
}

#[test]
fn a_cached_catalog_that_is_not_current_says_why() {
    let mut world = explore(world());
    assert!(!world.shows("explore-catalog-line"));
    for (state, line) in [
        (CatalogState::Offline, "Offline · showing the last catalog"),
        (CatalogState::Unavailable, "Couldn't refresh the catalog"),
        (
            CatalogState::Outdated,
            "Update SkillBinder to see the latest catalog",
        ),
    ] {
        let mut snapshot = super::world();
        snapshot.explore.state = state;
        world.publish(snapshot);
        let shown = world.text_of("explore-catalog-line");
        assert_eq!(shown.as_deref(), Some(line));
        assert!(world.shows("explore-trending"), "the cached one shows");
    }
}

#[test]
fn a_new_skill_wears_the_chip_until_it_is_no_longer_new() {
    let new = |on: bool| {
        let mut snapshot = world();
        let library = snapshot.library.iter_mut();
        for skill in library.flat_map(|library| &mut library.library.skills) {
            skill.new = on && skill.id == id("docx");
        }
        snapshot
    };
    let mut world = explore(new(true));
    let chips = |world: &World| world.keys("new-docx").len();
    assert_eq!(chips(&world), 1, "on its card");
    click(&mut world, "explore-repository-team");
    assert_eq!(chips(&world), 1, "the repository's docx is another source");
    // Turning it on or opening its page clears the mark in the library.
    world.publish(new(false));
    assert_eq!(chips(&world), 0);
}

#[test]
fn a_repository_expands_in_place_to_its_skills() {
    let mut world = explore(world());
    let row = "explore-repository-team";
    assert!(texts(&world).contains(&"acme/skills".to_owned()));
    assert!(texts(&world).contains(&TEAM.to_owned()));
    assert!(world.keys("explore-repository-skill-").is_empty());
    click(&mut world, row);
    let skills = ["pdf-forms", "deploy", "docx"]
        .map(|slug| format!("explore-repository-skill-{}", key("acme", slug)));
    assert_eq!(world.keys("explore-repository-skill-"), skills);
    assert!(world.focus_within(row), "the row keeps the focus");
    world.press(rune::Key::Enter);
    assert!(world.keys("explore-repository-skill-").is_empty());
}

#[test]
fn with_no_repository_the_empty_state_alone_offers_to_add_one() {
    let mut snapshot = world();
    snapshot.explore.repositories = Arc::default();
    let world = explore(snapshot);
    let title = world.text_of("explore-repositories-empty-title");
    assert_eq!(title.as_deref(), Some("No repositories yet"));
    assert!(world.shows("explore-add-first-repository"));
    assert!(!world.shows("explore-add-repository"));
}

#[test]
fn the_narrowest_tiles_keep_their_action_inside() {
    let mut world = World::showing_in((860.0, 588.0), world());
    go(&mut world);
    let elements = world.rt.elements();
    let found = |key: &str| {
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.unwrap_or_else(|| panic!("no {key}"))
    };
    let end = |e: &rune::ElementInfo| e.rect[0] + e.rect[2];
    let held = found(&format!("explore-card-{}", key("northwind", "docx")));
    let mark = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("in-library") && e.path.starts_with(&held.path));
    let mark = mark.unwrap_or_else(|| panic!("docx is in library"));
    assert!(end(mark) <= end(held), "{:?} in {:?}", mark.rect, held.rect);
    let card = found(&format!("explore-card-{}", key("lumen", "ui-review")));
    let install = found(&format!("explore-install-{}", key("lumen", "ui-review")));
    assert!(end(install) <= end(card));
}
