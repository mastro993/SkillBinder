//! A skill as Explore offers it: one whose folder is known, or a skills.sh result whose folder is
//! found once something needs it.

use super::{
    all_time_label, collides, in_library, install_error, installs_label, result_collides,
    result_in_library,
};
use skillbinder_client::Client;
use skillbinder_proto::{
    AppResult, AppSnapshot, CatalogSkill, InstallState, Resolution, SkillsShResult, install_key,
    normalized_url, owner_repo, result_key,
};

/// A [`Found`] that outlives the snapshot, such as the one an install runs on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Offer {
    Skill(CatalogSkill),
    SkillsSh(SkillsShResult),
}

impl Offer {
    pub(crate) fn found(&self) -> Found<'_> {
        match self {
            Self::Skill(skill) => Found::Skill(skill),
            Self::SkillsSh(result) => Found::Result(result),
        }
    }

    /// Installs it into the library, inactive, finding its folder first if it is not known.
    pub(crate) async fn install(self, client: &Client) -> AppResult<()> {
        match self {
            Self::Skill(skill) => client.install_skill(skill).await,
            Self::SkillsSh(result) => client.install_skills_sh(result).await,
        }
    }
}

/// The skill its folder resolved to, or the skills.sh result itself until then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Found<'a> {
    Skill(&'a CatalogSkill),
    Result(&'a SkillsShResult),
}

impl<'a> Found<'a> {
    pub(crate) fn offer(self) -> Offer {
        match self {
            Self::Skill(skill) => Offer::Skill(skill.clone()),
            Self::Result(result) => Offer::SkillsSh(result.clone()),
        }
    }

    /// What names its elements and its install: its repository and folder, since a slug can
    /// repeat across repositories, or its `skillId` until its folder is known.
    pub(crate) fn key(self) -> String {
        match self {
            Self::Skill(skill) => install_key(&skill.source),
            Self::Result(result) => result_key(result),
        }
    }

    /// Its repository URL and slug key, which a result already shown shares.
    pub(super) fn identity(self) -> (String, &'a str) {
        match self {
            Self::Skill(skill) => (normalized_url(&skill.source.url), &skill.key),
            Self::Result(result) => (normalized_url(&result.url), &result.key),
        }
    }

    pub(crate) fn name(self) -> &'a str {
        match self {
            Self::Skill(skill) => &skill.name,
            Self::Result(result) => &result.name,
        }
    }

    /// Its description, none for a result, which skills.sh does not describe.
    pub(crate) fn about(self) -> Option<&'a str> {
        match self {
            Self::Skill(skill) => Some(skill.description.as_str()),
            Self::Result(_) => None,
        }
        .filter(|about| !about.is_empty())
    }

    pub(crate) fn slug(self) -> &'a str {
        match self {
            Self::Skill(skill) => &skill.slug,
            Self::Result(result) => &result.skill_id,
        }
    }

    pub(crate) fn url(self) -> &'a str {
        match self {
            Self::Skill(skill) => &skill.source.url,
            Self::Result(result) => &result.url,
        }
    }

    /// Its installs as a row reads them, none for one of your repositories' skills.
    pub(crate) fn installs(self) -> Option<String> {
        match self {
            Self::Skill(skill) => installs_label(skill),
            Self::Result(result) => Some(all_time_label(result.installs)),
        }
    }

    pub(crate) fn in_library(self, snapshot: &AppSnapshot) -> bool {
        match self {
            Self::Skill(skill) => in_library(snapshot, skill),
            Self::Result(result) => result_in_library(snapshot, result),
        }
    }

    pub(crate) fn collides(self, snapshot: &AppSnapshot) -> bool {
        match self {
            Self::Skill(skill) => collides(snapshot, skill),
            Self::Result(result) => result_collides(snapshot, result),
        }
    }

    pub(crate) fn installing(self, snapshot: &AppSnapshot) -> bool {
        snapshot.explore.installs.get(&self.key()) == Some(&InstallState::Installing)
    }

    /// Whether its repository was searched and has no folder for it.
    pub(crate) fn is_missing(self, snapshot: &AppSnapshot) -> bool {
        let resolution = snapshot.explore.resolutions.get(&self.key());
        resolution == Some(&Resolution::NotFound)
    }

    /// Why its folder was not found, or why its last install failed while Install is still
    /// offered: a slug the library came to hold since, such as by a Pull, drops the line.
    pub(crate) fn problem(self, snapshot: &AppSnapshot) -> Option<String> {
        if self.is_missing(snapshot) {
            return Some(not_found(self.url()));
        }
        if self.in_library(snapshot) || self.collides(snapshot) {
            return None;
        }
        match snapshot.explore.installs.get(&self.key())? {
            InstallState::Failed(failure) => Some(install_error(self.slug(), self.url(), failure)),
            InstallState::Installing => None,
        }
    }
}

/// The repository at `url` has no folder for the skill.
pub(crate) fn not_found(url: &str) -> String {
    format!("Couldn't find this skill in {}", owner_repo(url))
}
