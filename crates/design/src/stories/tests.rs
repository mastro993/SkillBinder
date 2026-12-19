use super::STORIES;
use crate::kit::kit;
use crate::tokens::{radius, space, text as style};
use rune::{App, AppSpec, El, Env, el};
use rune_kit::Kit;
use std::collections::HashSet;

const README: &str = include_str!("../../README.md");

/// The stories the README's catalog rows name that the playground lacks.
fn missing<'a>(readme: &'a str, stories: &[&str]) -> Vec<&'a str> {
    let catalog = readme.split("\n## Catalog\n").nth(1).unwrap_or_default();
    let section = catalog.split("\n## ").next().unwrap_or_default();
    section
        .lines()
        .filter_map(|line| line.strip_prefix('|')?.split('|').next())
        .map(|cell| cell.trim().trim_matches('`'))
        // The header row and the row under it.
        .skip(2)
        .filter(|story| !stories.contains(story))
        .collect()
}

#[test]
fn every_catalog_row_has_a_story() {
    let names: Vec<&str> = STORIES.iter().map(|(name, _)| *name).collect();
    assert!(
        README.contains("\n## Catalog\n"),
        "the README has no catalog"
    );
    assert_eq!(missing(README, &names), Vec::<&str>::new());
}

#[test]
fn a_catalog_row_without_its_story_is_named() {
    let readme = "# Design\n\n## Catalog\n\n\
        | Story | Tier | Purpose | Main props |\n\
        | --- | --- | --- | --- |\n\
        | `Atoms/Button` | atom | Runs an action | `label`, `on_press` |\n\
        | `Molecules/Notice` | molecule | Says what happened | `tone` |\n\n\
        ## Tokens\n\n| `Not/A story` | a token table |\n";
    assert_eq!(missing(readme, &["Molecules/Notice"]), ["Atoms/Button"]);
}

/// A story's view and whether it draws in dark mode.
type Drawn = Option<(fn(&Kit) -> El, bool)>;

/// The texts `view` shows, drawn headless in light or dark mode as the playground draws it.
fn shown(view: fn(&Kit) -> El, dark: bool) -> Vec<String> {
    let size = (space::XL * space::XL, space::XL * space::XL);
    let draw = |drawn: &Drawn, _: &mut _| drawn.map_or_else(el, |(view, dark)| view(&kit(dark)));
    let app = App::new(AppSpec::new("Story", size, || None, draw)).init(move || Some((view, dark)));
    let mut rt = app.headless_runtime(size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt.elements()
        .iter()
        .filter_map(|e| e.text.clone())
        .collect()
}

fn names<T>(tokens: &[(&'static str, T)]) -> Vec<&'static str> {
    tokens.iter().map(|(name, _)| *name).collect()
}

#[test]
fn each_story_names_every_token_of_its_scale_in_both_modes() {
    let unique: HashSet<&str> = STORIES.iter().map(|(name, _)| *name).collect();
    assert_eq!(unique.len(), STORIES.len(), "two stories share a name");
    let scales = [names(style::ALL), names(space::ALL), names(radius::ALL)];
    for ((story, view), tokens) in STORIES.iter().zip(scales) {
        for dark in [false, true] {
            let texts = shown(*view, dark);
            for token in &tokens {
                assert!(
                    texts.iter().any(|text| text == token),
                    "{story} lacks {token}"
                );
            }
        }
    }
}
