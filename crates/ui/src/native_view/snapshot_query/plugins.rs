//! Plugin skills beside library skills (ADR 0041, T8): the ones Library lists for its tab,
//! segment, Updates, and search, the ones an agent's page lists, and which library skills share a
//! slug with a plugin's. A plugin skill is never a library skill: it has no `SkillId`, no folder,
//! and no update.

use super::{ActiveFilter, FilterCounts, LibraryFilter, Query};
use skillbinder_proto::{AppSnapshot, Plugin, PluginSkill, SkillId};
use std::collections::BTreeMap;

/// A skill a plugin ships, listed among library skills.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PluginEntry<'a> {
    pub plugin: &'a Plugin,
    pub skill: &'a PluginSkill,
}

impl PluginEntry<'_> {
    /// Active while its plugin is installed and on in at least one of your agents (L3).
    pub(crate) fn active(&self) -> bool {
        self.plugin.on_anywhere()
    }

    /// Search matches the slug or description, ignoring case; `search` is lowercase.
    pub(super) fn matches(&self, search: &str) -> bool {
        search.is_empty()
            || self.skill.slug.to_lowercase().contains(search)
            || self.skill.description.to_lowercase().contains(search)
    }
}

/// Every plugin's skills, plugins by name.
fn every(snapshot: &AppSnapshot) -> impl Iterator<Item = PluginEntry<'_>> {
    snapshot.plugins.plugins.iter().flat_map(|plugin| {
        plugin
            .skills
            .iter()
            .map(move |skill| PluginEntry { plugin, skill })
    })
}

/// The plugin skills Library lists for `query`: none under a folder tab or Updates, since a
/// plugin skill has neither (A16).
pub(super) fn library_plugin_skills<'a>(
    snapshot: &'a AppSnapshot,
    query: Query<'_>,
) -> Vec<PluginEntry<'a>> {
    if query.folder.is_some() || query.filter.updates {
        return Vec::new();
    }
    every(snapshot)
        .filter(|entry| entry.matches(query.search) && segment(entry, query.filter))
        .collect()
}

/// How many plugin skills each of Library's filters would show, as [`FilterCounts`] counts
/// library skills.
pub(super) fn plugin_counts(snapshot: &AppSnapshot, query: Query<'_>) -> FilterCounts {
    let count = |active| {
        let filter = LibraryFilter {
            active,
            ..query.filter
        };
        library_plugin_skills(snapshot, Query { filter, ..query }).len()
    };
    FilterCounts {
        all: count(ActiveFilter::All),
        active: count(ActiveFilter::Active),
        inactive: count(ActiveFilter::Inactive),
        updates: 0,
    }
}

/// The segment keeps `entry`.
fn segment(entry: &PluginEntry<'_>, filter: LibraryFilter) -> bool {
    match filter.active {
        ActiveFilter::All => true,
        ActiveFilter::Active => entry.active(),
        ActiveFilter::Inactive => !entry.active(),
    }
}

/// The plugin skills agent `id` loads: those of the plugins installed and on there (L4).
pub(crate) fn agent_plugin_skills<'a>(snapshot: &'a AppSnapshot, id: &str) -> Vec<PluginEntry<'a>> {
    every(snapshot)
        .filter(|entry| {
            entry
                .plugin
                .installs
                .iter()
                .any(|install| install.agent.id() == id && !install.off)
        })
        .collect()
}

/// How many skills Library lists with nothing narrowing it: every library skill and every
/// plugin skill (A17).
pub(crate) fn library_total(snapshot: &AppSnapshot) -> Option<usize> {
    let library = snapshot.library.as_ref()?;
    Some(library.library.skills.len() + every(snapshot).count())
}

/// The plugins shipping a skill whose slug each library skill shares, compared the way the
/// library compares slugs, plugins by name.
pub(crate) fn plugins_sharing(snapshot: &AppSnapshot) -> BTreeMap<&SkillId, Vec<&Plugin>> {
    let mut sharing: BTreeMap<&SkillId, Vec<&Plugin>> = BTreeMap::new();
    let Some(library) = &snapshot.library else {
        return sharing;
    };
    for entry in every(snapshot) {
        if let Some(id) = library.keys.get(&entry.skill.key) {
            let plugins = sharing.entry(id).or_default();
            if !plugins.iter().any(|plugin| plugin.id == entry.plugin.id) {
                plugins.push(entry.plugin);
            }
        }
    }
    sharing
}

/// The library skill whose slug `skill` shares, for its page's "Also in Library".
pub(crate) fn library_twin<'a>(
    snapshot: &'a AppSnapshot,
    skill: &PluginSkill,
) -> Option<&'a SkillId> {
    snapshot.library.as_ref()?.keys.get(&skill.key)
}

#[cfg(test)]
mod tests;
