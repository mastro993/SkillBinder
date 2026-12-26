//! The skills an agent's page lists from its plugins (ADR 0041). A plugin skill is never a
//! library skill: it has no `SkillId`, no folder, and no update.

use crate::pages::library::copies::Reader;
use crate::place::Resolved;
use skillbinder_proto::{AppSnapshot, Plugin, PluginSkill};

/// A skill a plugin ships, listed among library skills.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PluginEntry<'a> {
    pub plugin: &'a Plugin,
    pub skill: &'a PluginSkill,
}

impl PluginEntry<'_> {
    /// Whether `search`, lowercase and trimmed, matches the slug or the description.
    pub(super) fn matches(&self, search: &str) -> bool {
        search.is_empty()
            || self.skill.slug.to_lowercase().contains(search)
            || self.skill.description.to_lowercase().contains(search)
    }
}

/// The plugin skills loaded in `place`, plugins by name: on an agent's page those of the plugins
/// installed and on there, and none on Universal's or a workspace's page.
pub(super) fn plugin_skills<'a>(
    snapshot: &'a AppSnapshot,
    place: &Resolved<'_>,
) -> Vec<PluginEntry<'a>> {
    let Resolved::Agents { row, .. } = place else {
        return Vec::new();
    };
    let Reader::Agent(id) = &row.reader else {
        return Vec::new();
    };
    let on_there = |plugin: &&Plugin| {
        let mut installs = plugin.installs.iter();
        installs.any(|install| install.agent.id() == id && !install.off)
    };
    let plugins = snapshot.plugins.plugins.iter().filter(on_there);
    plugins
        .flat_map(|plugin| {
            let skills = plugin.skills.iter();
            skills.map(move |skill| PluginEntry { plugin, skill })
        })
        .collect()
}
