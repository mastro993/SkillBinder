//! What a search finds, derived from the snapshot alone: the catalog's skills, then your
//! repositories' by name, a skill both curated and in one of your repositories shown once, as
//! curated.

use super::creator_of;
use skillbinder_proto::{Catalog, CatalogSkill, Repository, owner_repo, same_source};

/// Where search looks: the catalog and your repositories.
#[derive(Clone, Copy)]
pub(crate) struct Local<'a> {
    pub catalog: &'a Catalog,
    pub repositories: &'a [Repository],
}

impl<'a> Local<'a> {
    /// Whether `skill` matches `search`, already lowercased, by its name, description, creator,
    /// or repository's `owner/repo`, so a search for its host or scheme matches nothing.
    fn matches(self, skill: &CatalogSkill, search: &str) -> bool {
        let creator = creator_of(self.catalog, skill);
        let repository = owner_repo(&skill.source.url);
        [
            skill.name.as_str(),
            skill.description.as_str(),
            repository.as_str(),
        ]
        .into_iter()
        .chain(creator.map(|creator| creator.name.as_str()))
        .chain(creator.map(|creator| creator.id.as_str()))
        .any(|text| text.to_lowercase().contains(search))
    }

    /// The catalog's skills matching `search`, most installs this week first.
    fn curated(self, search: &'a str) -> impl Iterator<Item = &'a CatalogSkill> {
        self.catalog
            .skills
            .iter()
            .filter(move |skill| self.matches(skill, search))
    }

    /// Repository `repository`'s skills matching `search`, by name.
    fn listed(self, repository: &'a Repository, search: &str) -> Vec<&'a CatalogSkill> {
        let mut skills: Vec<_> = repository
            .skills
            .iter()
            .filter(|skill| self.matches(skill, search))
            .collect();
        skills.sort_by(|a, b| a.name.cmp(&b.name));
        skills
    }

    /// The results for `search`, already lowercased: the catalog's, then your repositories' that
    /// the catalog does not list, by name.
    pub(crate) fn results(self, search: &'a str) -> Vec<&'a CatalogSkill> {
        let mut listed: Vec<_> = self
            .repositories
            .iter()
            .flat_map(|repository| self.listed(repository, search))
            .filter(|skill| {
                !self
                    .catalog
                    .skills
                    .iter()
                    .any(|curated| same_source(&curated.source, &skill.source))
            })
            .collect();
        listed.sort_by(|a, b| a.name.cmp(&b.name));
        self.curated(search).chain(listed).collect()
    }
}
