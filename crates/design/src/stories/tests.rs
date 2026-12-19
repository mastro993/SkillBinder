use super::STORIES;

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
