mod repositories;
mod search;
mod skills_sh;

pub(crate) use repositories::{failures, installable, toast};
pub(crate) use search::Local;
pub(crate) use skills_sh::{result_collides, result_in_library};

use skillbinder_proto::{
    AppSnapshot, Catalog, CatalogOrigin, CatalogSkill, Creator, InstallFailure, Skill, SkillSource,
    owner_repo, same_source,
};

/// The creator who publishes `skill`; `None` for one of your repositories' skills or a skills.sh
/// result.
pub(crate) fn creator_of<'a>(catalog: &'a Catalog, skill: &CatalogSkill) -> Option<&'a Creator> {
    let CatalogOrigin::Curated { creator } = &skill.origin else {
        return None;
    };
    catalog.creators.iter().find(|known| &known.id == creator)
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
    let library = snapshot.library.as_ref()?;
    library
        .keys
        .get(key)
        .and_then(|id| library.library.skills.iter().find(|held| &held.id == id))
        .filter(|held| held.source.as_ref().is_some_and(&same))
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
        InstallFailure::NotFound => format!("Couldn't find this skill in {repository}"),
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
