//! What Your repositories shows, derived from the snapshot alone: the skills Install all
//! installs, and how an Install all ended (R3, R5).

use super::install_error;
use rune::Icon;
use skillbinder_design::icons::{GITHUB, LOCK};
use skillbinder_proto::{AppSnapshot, InstallAllOutcome, Repository, normalized_url};

/// A repository's glyph: a padlock for an SSH or SCP-style URL, GitHub's mark otherwise. The app
/// cannot tell which repositories are private.
pub(crate) fn repository_glyph(url: &str) -> &'static Icon {
    if normalized_url(url).starts_with("ssh://") {
        &LOCK
    } else {
        &GITHUB
    }
}

/// How many of `repository`'s skills Install all installs: those whose slug the library does
/// not hold.
pub(crate) fn installable(snapshot: &AppSnapshot, repository: &Repository) -> usize {
    let held = |key: &str| {
        snapshot
            .library
            .as_ref()
            .is_some_and(|library| library.keys.contains_key(key))
    };
    repository
        .skills
        .iter()
        .filter(|skill| !held(&skill.key))
        .count()
}

/// The row's summary of an ended Install all: "Installed 14", or "Installed 13 · 1 failed".
pub(crate) fn summary(outcome: &InstallAllOutcome) -> String {
    match outcome.failed.len() {
        0 => format!("Installed {}", outcome.installed.len()),
        failed => format!("Installed {} · {failed} failed", outcome.installed.len()),
    }
}

/// The toast of an ended Install all: "Installed 14 skills", or "Installed 13 · 1 failed".
pub(crate) fn toast(outcome: &InstallAllOutcome) -> String {
    match (outcome.installed.len(), outcome.failed.len()) {
        (1, 0) => "Installed 1 skill".to_owned(),
        (installed, 0) => format!("Installed {installed} skills"),
        _ => summary(outcome),
    }
}

/// The summary's tooltip: each failed skill's error line, one per line.
pub(crate) fn failures(repository: &Repository, outcome: &InstallAllOutcome) -> String {
    outcome
        .failed
        .iter()
        .map(|(slug, failure)| install_error(slug, &repository.url, failure))
        .collect::<Vec<_>>()
        .join("\n")
}
