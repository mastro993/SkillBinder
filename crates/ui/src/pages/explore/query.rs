//! What Explore shows, derived from the snapshot alone: Trending, Popular creators, the results a
//! search and a picked source narrow it to, their source chips, "In library", and New, and
//! skills.sh's results beside them.

mod found;
mod preview;
mod repositories;
mod search;
mod skills_sh;

pub(crate) use found::{Found, Offer, not_found};
pub(crate) use preview::{browser_url, front_matter_label, preview_state};
pub(crate) use repositories::{failures, installable, repository_glyph, summary, toast};
pub(crate) use search::{Chip, Local, Source};
pub(crate) use skills_sh::{Remote, remote, result_collides, result_in_library};

use crate::snapshot_query::library_skill;
use skillbinder_proto::{
    AppSnapshot, Catalog, CatalogOrigin, CatalogSkill, Creator, InstallFailure, Skill, SkillId,
    SkillSource, owner_repo, same_source,
};
use std::cmp::Reverse;

/// How many cards Trending shows.
pub(crate) const TRENDING: usize = 6;
/// How many creator chips show with a picked source and no search.
const HOME_CHIPS: usize = 4;

/// A creator with their skills' count and installs this week.
#[derive(Debug, PartialEq)]
pub(crate) struct Ranked<'a> {
    pub creator: &'a Creator,
    pub skills: usize,
    pub installs: u64,
}

/// The creator who publishes `skill`; `None` for one of your repositories' skills or a skills.sh
/// result.
pub(crate) fn creator_of<'a>(catalog: &'a Catalog, skill: &CatalogSkill) -> Option<&'a Creator> {
    let CatalogOrigin::Curated { creator } = &skill.origin else {
        return None;
    };
    catalog.creators.iter().find(|known| &known.id == creator)
}

/// Whether `skill` is published by the creator `id`.
fn by(skill: &CatalogSkill, id: &str) -> bool {
    matches!(&skill.origin, CatalogOrigin::Curated { creator } if creator == id)
}

/// The skills with the most installs this week; the catalog keeps them in that order.
pub(crate) fn trending(catalog: &Catalog) -> &[CatalogSkill] {
    &catalog.skills[..catalog.skills.len().min(TRENDING)]
}

/// Every creator with their skills' count and installs this week, most installs first.
pub(crate) fn popular_creators<'a>(catalog: &'a Catalog) -> Vec<Ranked<'a>> {
    let rank = |creator: &'a Creator| {
        let skills = catalog.skills.iter().filter(|skill| by(skill, &creator.id));
        let (skills, installs) =
            skills.fold((0, 0), |(n, sum), skill| (n + 1, sum + skill.installs_week));
        Ranked {
            creator,
            skills,
            installs,
        }
    };
    let mut ranked: Vec<_> = catalog.creators.iter().map(rank).collect();
    ranked.sort_by_key(|ranked| Reverse(ranked.installs));
    ranked
}

/// The library skill holding `skill` from the same source, when it is New there.
pub(crate) fn new_in_library<'a>(
    snapshot: &'a AppSnapshot,
    skill: &CatalogSkill,
) -> Option<&'a SkillId> {
    let held = held(snapshot, skill).filter(|held| held.new);
    held.map(|held| &held.id)
}

/// Whether the library holds `skill`'s slug from the same source.
pub(crate) fn in_library(snapshot: &AppSnapshot, skill: &CatalogSkill) -> bool {
    held(snapshot, skill).is_some()
}

fn held<'a>(snapshot: &'a AppSnapshot, skill: &CatalogSkill) -> Option<&'a Skill> {
    held_from(snapshot, &skill.key, |source| {
        same_source(source, &skill.source)
    })
}

fn held_from<'a>(
    snapshot: &'a AppSnapshot,
    key: &str,
    same: impl Fn(&SkillSource) -> bool,
) -> Option<&'a Skill> {
    let id = snapshot.library.as_ref()?.keys.get(key)?;
    library_skill(snapshot, id).filter(|held| held.source.as_ref().is_some_and(&same))
}

/// Whether the library holds `skill`'s slug from another source or from none, so installing it
/// is refused.
pub(crate) fn collides(snapshot: &AppSnapshot, skill: &CatalogSkill) -> bool {
    snapshot
        .library
        .as_ref()
        .is_some_and(|library| library.keys.contains_key(&skill.key))
        && !in_library(snapshot, skill)
}

pub(crate) fn install_error(slug: &str, url: &str, failure: &InstallFailure) -> String {
    let repository = owner_repo(url);
    match failure {
        InstallFailure::Access => format!("Couldn't install. Check your access to {repository}."),
        InstallFailure::Offline => "Couldn't install: no connection.".to_owned(),
        InstallFailure::NotFound => not_found(url),
        InstallFailure::Blocked => format!("Couldn't install {slug}: it is blocked."),
        InstallFailure::Invalid => {
            format!("Couldn't install {slug}: its SKILL.md metadata is invalid.")
        }
        InstallFailure::Empty => format!("Couldn't install {slug}: its folder has no files."),
        InstallFailure::Other(message) => format!("Couldn't install {slug}. {message}"),
    }
}

pub(crate) fn installs_label(skill: &CatalogSkill) -> Option<String> {
    match skill.origin {
        CatalogOrigin::Curated { .. } => Some(format!("+{} this week", count(skill.installs_week))),
        CatalogOrigin::SkillsSh { installs } => Some(all_time_label(installs)),
        CatalogOrigin::Repository { .. } => None,
    }
}

pub(crate) fn all_time_label(installs: u64) -> String {
    format!("{} installs", count(installs))
}

fn count(installs: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "One decimal is shown.")]
    let value = installs as f64;
    let (scaled, unit) = match installs {
        0..1_000 => return installs.to_string(),
        1_000..999_950 => (value / 1_000., "k"),
        _ => (value / 1_000_000., "M"),
    };
    let text = format!("{scaled:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text);
    format!("{text}{unit}")
}

#[cfg(test)]
mod tests;
