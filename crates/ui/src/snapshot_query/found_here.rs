//! The found skills a place's page lists (ADR 0036): those the latest completed scan found there
//! that are not in library, each once by key, the ignored ones marked.

use crate::pages::import::found::{found_skills, skill_directory};
use crate::pages::import::review::place_name;
use crate::place::Resolved;
use skillbinder_proto::{AppSnapshot, Candidate, CandidateLocation, Workspace};
use std::path::Path;

/// One found skill a page lists.
#[derive(Debug)]
pub(crate) struct FoundRow<'a> {
    /// The slug compared under folding, which an ignore names.
    pub key: &'a str,
    /// The version the row reads: the preferred one, else the first.
    pub shown: &'a Candidate,
    /// Where any version was found in the page's place, in scan order.
    pub here: Vec<&'a CandidateLocation>,
    /// Where any version was found anywhere else, in scan order.
    pub elsewhere: Vec<&'a CandidateLocation>,
    /// Its key is ignored.
    pub ignored: bool,
}

impl FoundRow<'_> {
    /// Whether `search`, lowercase and trimmed, matches the slug or the description.
    pub(crate) fn matches(&self, search: &str) -> bool {
        search.is_empty()
            || self.shown.slug.to_lowercase().contains(search)
            || self.shown.description.to_lowercase().contains(search)
    }

    /// The directories holding it in `workspace`, relative to its folder, such as
    /// `.claude/skills`, each once.
    pub(crate) fn dirs_in(&self, workspace: &Workspace) -> Vec<String> {
        let dirs = self.here.iter().map(|location| {
            let directory = skill_directory(location);
            Path::new(&directory)
                .strip_prefix(&workspace.path)
                .map_or(directory.clone(), |inner| inner.display().to_string())
        });
        each_once(dirs)
    }

    /// The other places it was found in, as the app names them, each once.
    pub(crate) fn also_in(&self, snapshot: &AppSnapshot) -> Vec<String> {
        let places = self.elsewhere.iter().map(|location| {
            place_name(
                &skill_directory(location),
                &snapshot.agents,
                &snapshot.workspaces,
                &snapshot.home,
            )
        });
        each_once(places)
    }
}

/// `names` in order, each the first time it comes.
fn each_once(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for name in names {
        if !kept.contains(&name) {
            kept.push(name);
        }
    }
    kept
}

/// The found skills of `place`'s page, by key: each skill the latest completed scan found there
/// that is not in library. None before a scan completes.
pub(crate) fn found_here<'a>(snapshot: &'a AppSnapshot, place: &Resolved<'_>) -> Vec<FoundRow<'a>> {
    let candidates = snapshot.scan.iter().flat_map(|scan| &scan.candidates);
    let listed: Vec<&Candidate> = candidates
        .filter(|candidate| candidate.in_library().is_none())
        .collect();
    let mut rows: Vec<FoundRow<'a>> = found_skills(&listed)
        .into_iter()
        .filter_map(|skill| {
            let versions = &skill.versions;
            let preferred = versions.iter().find(|version| version.preferred);
            let shown = *preferred.or(versions.first())?;
            let (here, elsewhere) = versions
                .iter()
                .flat_map(|version| &version.locations)
                .partition::<Vec<_>, _>(|location| place.found(location));
            (!here.is_empty()).then_some(FoundRow {
                key: skill.key,
                shown,
                here,
                elsewhere,
                ignored: snapshot.ignored.contains_key(skill.key),
            })
        })
        .collect();
    rows.sort_by_key(|row| row.key);
    rows
}

#[cfg(test)]
mod tests;
