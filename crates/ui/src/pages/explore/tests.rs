//! Explore headless (ADR 0046, layer 1), on a small world: a catalog of three creators, two of
//! your repositories, and a library that holds docx from the catalog's source and lint from none.

mod installing;
mod results;
mod sections;
mod skills_sh;

use crate::snapshot_query::fixture::{Fixture, id};
use crate::state::{Route, State};
use crate::testing::World;
use skillbinder_proto::{
    AppSnapshot, Catalog, CatalogOrigin, CatalogSkill, CatalogState, Creator, Repository,
    RepositoryId, SkillSource,
};
use std::sync::Arc;

/// `slug` in `creator`'s repository, with `installs` this week.
pub(crate) fn curated(slug: &str, creator: &str, installs: u64) -> CatalogSkill {
    CatalogSkill {
        slug: slug.to_owned(),
        key: slug.to_owned(),
        name: slug.to_owned(),
        description: format!("The {slug} skill."),
        origin: CatalogOrigin::Curated {
            creator: creator.to_owned(),
        },
        source: source(&format!("https://github.com/{creator}/skills.git"), slug),
        installs_week: installs,
    }
}

fn source(url: &str, slug: &str) -> SkillSource {
    SkillSource {
        url: url.to_owned(),
        reference: None,
        path: format!("skills/{slug}"),
    }
}

/// What names `slug` of `owner`'s elements.
pub(crate) fn key(owner: &str, slug: &str) -> String {
    format!("https://github.com/{owner}/skills#skills/{slug}")
}

/// Your repository `name` at `url`, listing `slugs`.
pub(crate) fn repository(name: &str, url: &str, slugs: &[&str]) -> Repository {
    let id = RepositoryId(name.to_owned());
    let listed = slugs.iter().map(|slug| CatalogSkill {
        origin: CatalogOrigin::Repository { id: id.clone() },
        source: source(url, slug),
        ..curated(slug, "", 0)
    });
    Repository {
        skills: listed.collect(),
        id,
        url: url.to_owned(),
        listed_at: 0,
        added_at: 0,
    }
}

/// The world this module describes, with Git and a current catalog.
pub(crate) fn world() -> AppSnapshot {
    let mut snapshot = Fixture::new()
        .skill("docx", "Writes documents.", None)
        .skill("lint", "Checks code.", None)
        .build();
    snapshot.bootstrap.git_version = Some("2.47.0".to_owned());
    hold(&mut snapshot, "docx", "https://github.com/northwind/skills");
    let creator = |id: &str, name: &str| Creator {
        id: id.to_owned(),
        name: name.to_owned(),
        avatar: None,
    };
    let explore = &mut snapshot.explore;
    explore.state = CatalogState::Ready;
    explore.catalog = Some(Arc::new(Catalog {
        creators: vec![
            creator("northwind", "Northwind Labs"),
            creator("lumen", "Lumen Studio"),
            creator("quill", "Quill & Co"),
        ],
        skills: vec![
            curated("ui-review", "lumen", 48_200),
            curated("pdf-tools", "northwind", 12_400),
            curated("docx", "northwind", 8_300),
            curated("lint", "lumen", 2_100),
            curated("essay-coach", "quill", 1_200),
            curated("outline", "quill", 900),
            curated("footnotes", "quill", 20),
        ],
    }));
    explore.repositories = Arc::new(vec![
        repository("team", TEAM, &["pdf-forms", "deploy", "docx"]),
        repository("private", "git@github.com:acme/private.git", &["audit"]),
    ]);
    snapshot
}

pub(crate) const TEAM: &str = "https://github.com/acme/skills.git";

/// The library's `slug` came from `url`.
pub(crate) fn hold(snapshot: &mut AppSnapshot, slug: &str, url: &str) {
    let skills = snapshot.library.iter_mut();
    let mut skills = skills.flat_map(|library| &mut library.library.skills);
    let held = skills.find(|skill| skill.id == id(slug));
    let held = held.unwrap_or_else(|| panic!("the library holds {slug}"));
    held.source = Some(source(url, slug));
}

/// The app showing `snapshot` on Explore.
pub(crate) fn explore(snapshot: AppSnapshot) -> World {
    let mut world = World::showing(snapshot);
    go(&mut world);
    world
}

pub(crate) fn go(world: &mut World) {
    world.rt.click("nav-explore");
    world.frame();
}

pub(crate) fn click(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

/// Types `text` in the search.
fn search(world: &mut World, text: &str) {
    world.rt.click("explore-search");
    world.rt.key(rune::KeyEvent {
        key: rune::Key::Text(text.to_owned()),
        mods: rune::Mods::NONE,
    });
    world.frame();
}

/// The texts `world` shows, in order.
pub(crate) fn texts(world: &World) -> Vec<String> {
    let elements = world.rt.elements().into_iter();
    let shown = elements.filter(|element| !element.exiting);
    shown.filter_map(|element| element.text).collect()
}

fn route(s: &State) -> Option<&Route> {
    s.window.as_ref().map(|window| window.nav.route())
}
