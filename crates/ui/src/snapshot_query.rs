//! Page state derived from the app snapshot: where each library skill is on, whether it is
//! Active, and which skills Library shows for its folder tab, search, and filters. Render files
//! keep only layout. The active preset is an argument, since the view prefers a preset just
//! clicked over the snapshot's.

use crate::pages::library::copies::{AgentRow, Reader, agent_rows};
use crate::pages::library::targets as library_targets;
use crate::pages::workspace::targets::{self as workspace_targets, NAME_SEPARATOR, dir_rows};
use skillbinder_proto::{
    AppSnapshot, FolderId, LibrarySnapshot, PresetId, Skill, SkillId, Targets, Workspace,
    WorkspaceTargets,
};

/// Whether skill `id`'s source has a newer version. Drift and a failed check are not updates.
pub(crate) fn has_update(snapshot: &AppSnapshot, id: &SkillId) -> bool {
    snapshot
        .updates
        .get(id)
        .is_some_and(|update| update.available())
}

/// One toggle: a skill directory and every agent that reads it. Agents that read the same
/// directory are one toggle, since the directory is what holds the copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    /// The first row reading the directory, whose reader, name, and logo the toggle shows.
    pub row: AgentRow,
    /// What the toggle changes: agent ids for your agents, directories for a workspace.
    pub keys: Vec<String>,
    /// The name of every agent that reads the directory.
    pub readers: Vec<String>,
}

impl Entry {
    /// Groups rows, each with its keys, by the folder they resolve to, keeping the first row of
    /// each and their order.
    pub(crate) fn grouped(rows: impl IntoIterator<Item = (AgentRow, Vec<String>)>) -> Vec<Self> {
        let mut entries: Vec<Self> = Vec::new();
        for (row, keys) in rows {
            let readers = row.names.clone();
            match entries
                .iter_mut()
                .find(|entry| entry.row.resolved == row.resolved)
            {
                Some(entry) => {
                    entry.keys.extend(keys);
                    entry.readers.extend(readers);
                }
                None => entries.push(Self { row, keys, readers }),
            }
        }
        entries
    }

    /// Every agent that reads the directory, by name, the one whose logo it shows first.
    pub(crate) fn names(&self) -> Vec<&str> {
        self.readers.iter().map(String::as_str).collect()
    }

    /// What a pill reads: the name of the agent whose logo it shows, then `+<N>` for the other
    /// agents that read the directory. Universal reads as itself.
    pub(crate) fn label(&self) -> String {
        match (&self.row.reader, self.names().as_slice()) {
            (Reader::Agent(_), [first, rest @ ..]) if !rest.is_empty() => {
                format!("{first} +{}", rest.len())
            }
            _ => self.row.name.clone(),
        }
    }

    /// The tooltip's second line: the agents that read the directory, when the pill's label does
    /// not already say it, as Universal's and a counted one's do not.
    pub(crate) fn detail(&self) -> Option<String> {
        let universal = matches!(self.row.reader, Reader::Universal(_));
        let listed = self.readers.join(NAME_SEPARATOR);
        ((universal || self.readers.len() > 1) && listed != self.label()).then_some(listed)
    }
}

/// Library skill `id`, while the loaded library has it.
pub(crate) fn library_skill<'a>(snapshot: &'a AppSnapshot, id: &SkillId) -> Option<&'a Skill> {
    let library = snapshot.library.as_ref()?;
    let skills = &library.library.skills;
    skills.iter().find(|skill| &skill.id == id)
}

/// A workspace and the directories its line offers.
pub(crate) struct WorkspaceEntries<'a> {
    pub workspace: &'a Workspace,
    pub entries: Vec<Entry>,
}

/// Every place a skill can be on: your agents' directories, then each workspace's, in sidebar
/// order. Built once per render.
pub(crate) struct Places<'a> {
    pub agents: Vec<Entry>,
    pub workspaces: Vec<WorkspaceEntries<'a>>,
    /// Every listed agent's id: the agents a fixed list keeps when a pill turns off from All
    /// agents.
    every: Vec<String>,
}

impl<'a> Places<'a> {
    pub(crate) fn new(snapshot: &'a AppSnapshot) -> Self {
        let agents = Entry::grouped(
            agent_rows(&snapshot.agents, &snapshot.home)
                .into_iter()
                .map(|row| {
                    let ids = row.ids.clone();
                    (row, ids)
                }),
        );
        let workspaces = snapshot
            .workspaces
            .iter()
            .map(|workspace| WorkspaceEntries {
                workspace,
                entries: Entry::grouped(
                    dir_rows(&snapshot.agents, workspace, &snapshot.home)
                        .into_iter()
                        // A workspace with agents offers only those; one without offers the
                        // directories of your agents.
                        .filter(|row| {
                            workspace.dirs.is_empty() || workspace.dirs.contains(&row.dir)
                        })
                        .map(|row| (row.row, vec![row.dir])),
                ),
            })
            .collect();
        let every = agents
            .iter()
            .flat_map(|entry| entry.keys.iter().cloned())
            .collect();
        Self {
            agents,
            workspaces,
            every,
        }
    }

    /// Where `skill` is on: each entry held or not, through the `active` preset and each
    /// workspace.
    pub(crate) fn of(&self, skill: &'a Skill, active: &PresetId) -> SkillPlaces<'_> {
        let targets = skill.presets.get(active);
        let agents = self
            .agents
            .iter()
            .map(|entry| Held {
                held: library_targets::held(targets, &entry.keys),
                entry,
            })
            .collect();
        let workspaces = self
            .workspaces
            .iter()
            .map(|place| {
                let targets = place.workspace.skills.get(&skill.id);
                WorkspacePlace {
                    workspace: place.workspace,
                    entries: place
                        .entries
                        .iter()
                        .map(|entry| Held {
                            held: workspace_targets::held(
                                targets,
                                &entry.keys,
                                &place.workspace.dirs,
                            ),
                            entry,
                        })
                        .collect(),
                    targets,
                }
            })
            .collect();
        SkillPlaces {
            skill: &skill.id,
            agents,
            targets,
            every: &self.every,
            workspaces,
        }
    }
}

/// An entry and whether the skill is held there.
pub(crate) struct Held<'a> {
    pub entry: &'a Entry,
    pub held: bool,
}

/// One workspace's line for a skill.
pub(crate) struct WorkspacePlace<'a> {
    pub workspace: &'a Workspace,
    /// What the workspace holds the skill for, while it holds it.
    pub targets: Option<&'a WorkspaceTargets>,
    /// The directories the line offers, each held or not.
    pub entries: Vec<Held<'a>>,
}

impl WorkspacePlace<'_> {
    /// The workspace holds the skill, even for no directory it uses.
    pub(crate) fn holds(&self) -> bool {
        self.targets.is_some()
    }

    /// The workspace's folder is missing, so its line is inert.
    pub(crate) fn missing(&self) -> bool {
        self.workspace.missing
    }

    /// The workspace uses no agent yet, so its line offers your agents' directories.
    pub(crate) fn uses_none(&self) -> bool {
        self.workspace.dirs.is_empty()
    }

    /// The names of the directories that hold the skill, for the workspace chip's tooltip.
    pub(crate) fn held_names(&self) -> String {
        self.entries
            .iter()
            .filter(|held| held.held)
            .map(|held| held.entry.row.name.as_str())
            .collect::<Vec<_>>()
            .join(NAME_SEPARATOR)
    }

    /// The workspace's targets after toggling `entry`; `None` deactivates the skill there.
    pub(crate) fn toggled(&self, entry: &Entry) -> Option<WorkspaceTargets> {
        workspace_targets::toggled(self.targets, &entry.keys, &self.workspace.dirs)
    }
}

/// Where one skill is on: your agents through the active preset, and each workspace.
pub(crate) struct SkillPlaces<'a> {
    pub skill: &'a SkillId,
    pub agents: Vec<Held<'a>>,
    /// What the active preset holds the skill for, while it holds it.
    pub targets: Option<&'a Targets>,
    /// Every listed agent's id.
    every: &'a [String],
    pub workspaces: Vec<WorkspacePlace<'a>>,
}

impl<'a> SkillPlaces<'a> {
    /// The active preset holds the skill for all your agents, including ones chosen later.
    pub(crate) fn all_agents(&self) -> bool {
        self.targets == Some(&Targets::AllAgents)
    }

    /// The active preset's targets after toggling `entry`. An empty list removes the skill from
    /// the preset.
    pub(crate) fn toggled(&self, entry: &Entry) -> Targets {
        library_targets::toggled(self.targets, &entry.keys, self.every)
    }

    /// Your agents' entries that hold the skill, in Agents section order.
    pub(crate) fn held_agents(&self) -> impl Iterator<Item = &'a Entry> + '_ {
        self.agents
            .iter()
            .filter(|held| held.held)
            .map(|held| held.entry)
    }

    /// The workspaces that hold the skill, in sidebar order.
    pub(crate) fn holding_workspaces(&self) -> impl Iterator<Item = &WorkspacePlace<'a>> {
        self.workspaces.iter().filter(|place| place.holds())
    }

    /// On right now: held for one of your agents, or by a workspace.
    pub(crate) fn is_active(&self) -> bool {
        self.agents.iter().any(|held| held.held) || self.workspaces.iter().any(|w| w.holds())
    }
}

/// Whether `skill` is on right now: the `active` preset holds it for one of your agents, or a
/// workspace holds it, even one whose folder is missing.
fn is_active(places: &Places<'_>, skill: &Skill, active: &PresetId) -> bool {
    let held = skill.presets.get(active).is_some_and(|targets| {
        places
            .agents
            .iter()
            .any(|entry| library_targets::held(Some(targets), &entry.keys))
    });
    held || places
        .workspaces
        .iter()
        .any(|place| place.workspace.skills.contains_key(&skill.id))
}

/// Which skills the Active segment keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ActiveFilter {
    #[default]
    All,
    Active,
    Inactive,
}

/// Library's filters, which last the session: All with Updates off at launch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LibraryFilter {
    pub active: ActiveFilter,
    /// Only skills whose source has a newer version.
    pub updates: bool,
}

impl LibraryFilter {
    /// A segment or Updates narrows the list.
    pub(crate) fn narrows(self) -> bool {
        self.active != ActiveFilter::All || self.updates
    }
}

/// What Library lists: the folder tab, the search, and the filters.
#[derive(Clone, Copy)]
pub(crate) struct Query<'a> {
    pub folder: Option<&'a FolderId>,
    /// The search, lowercase and trimmed.
    pub search: &'a str,
    pub filter: LibraryFilter,
    /// A skill listed even when the filters would leave it out: the one whose popover is open.
    pub keep: Option<&'a SkillId>,
}

/// The skills Library shows, by name.
pub(crate) fn library_skills<'a>(
    snapshot: &'a AppSnapshot,
    places: &Places<'_>,
    active: &PresetId,
    query: Query<'_>,
) -> Vec<&'a Skill> {
    let Some(library) = &snapshot.library else {
        return Vec::new();
    };
    let mut shown: Vec<&Skill> = library
        .library
        .skills
        .iter()
        .filter(|skill| {
            scoped(skill, library, query.folder, query.search)
                && (query.keep == Some(&skill.id)
                    || filtered(snapshot, places, active, skill, query.filter))
        })
        .collect();
    shown.sort_by_cached_key(|skill| name_order(skill));
    shown
}

/// One entry of Library's list.
#[derive(Debug)]
pub(crate) enum LibraryEntry<'a> {
    Skill(&'a Skill),
    /// A skill a plugin ships, read-only (ADR 0041).
    Plugin(PluginEntry<'a>),
}

/// Library's list: the library skills and the plugin skills `query` keeps, by slug as a place's
/// list sorts them.
pub(crate) fn library_list<'a>(
    snapshot: &'a AppSnapshot,
    places: &Places<'_>,
    active: &PresetId,
    query: Query<'_>,
) -> Vec<LibraryEntry<'a>> {
    let skills = library_skills(snapshot, places, active, query).into_iter();
    let plugins = library_plugin_skills(snapshot, query).into_iter();
    let mut entries: Vec<LibraryEntry<'a>> = skills
        .map(LibraryEntry::Skill)
        .chain(plugins.map(LibraryEntry::Plugin))
        .collect();
    // Stable, so the skill whose popover is open keeps its place.
    entries.sort_by_cached_key(|entry| match entry {
        LibraryEntry::Skill(skill) => PlaceEntry::Library(skill).order(),
        LibraryEntry::Plugin(entry) => PlaceEntry::Plugin(*entry).order(),
    });
    entries
}

/// How many skills each filter would show, with the folder tab, the search, and the other
/// filters applied: a segment's count applies Updates, and Updates' count applies the segment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FilterCounts {
    pub all: usize,
    pub active: usize,
    pub inactive: usize,
    pub updates: usize,
}

impl FilterCounts {
    /// These counts and `other`'s together, as Library counts plugin skills beside library ones.
    pub(crate) fn plus(self, other: Self) -> Self {
        Self {
            all: self.all + other.all,
            active: self.active + other.active,
            inactive: self.inactive + other.inactive,
            updates: self.updates + other.updates,
        }
    }
}

pub(crate) fn filter_counts(
    snapshot: &AppSnapshot,
    places: &Places<'_>,
    active: &PresetId,
    query: Query<'_>,
) -> FilterCounts {
    let Some(library) = &snapshot.library else {
        return FilterCounts::default();
    };
    let count = |filter: LibraryFilter| {
        library
            .library
            .skills
            .iter()
            .filter(|skill| {
                scoped(skill, library, query.folder, query.search)
                    && filtered(snapshot, places, active, skill, filter)
            })
            .count()
    };
    let updates = query.filter.updates;
    let segment = |active| LibraryFilter { active, updates };
    FilterCounts {
        all: count(segment(ActiveFilter::All)),
        active: count(segment(ActiveFilter::Active)),
        inactive: count(segment(ActiveFilter::Inactive)),
        updates: count(LibraryFilter {
            updates: true,
            ..query.filter
        }),
    }
}

/// Library's counts with no folder tab, search, or filter, which `skillbinder status` reports.
pub(crate) fn library_counts(snapshot: &AppSnapshot, active: &PresetId) -> FilterCounts {
    let query = Query {
        folder: None,
        search: "",
        filter: LibraryFilter::default(),
        keep: None,
    };
    filter_counts(snapshot, &Places::new(snapshot), active, query)
}

/// `folder`, or any without one, and `search`, lowercase, keep `skill`.
fn scoped(
    skill: &Skill,
    library: &LibrarySnapshot,
    folder: Option<&FolderId>,
    search: &str,
) -> bool {
    folder.is_none_or(|id| skill.folder_id.as_ref() == Some(id)) && matches(skill, library, search)
}

/// The segment and Updates keep `skill`.
fn filtered(
    snapshot: &AppSnapshot,
    places: &Places<'_>,
    active: &PresetId,
    skill: &Skill,
    filter: LibraryFilter,
) -> bool {
    let segment = match filter.active {
        ActiveFilter::All => true,
        ActiveFilter::Active => is_active(places, skill, active),
        ActiveFilter::Inactive => !is_active(places, skill, active),
    };
    segment && (!filter.updates || has_update(snapshot, &skill.id))
}

/// Alphabetical by slug ignoring case, then by slug so equal names keep a stable order.
fn name_order(skill: &Skill) -> (String, String) {
    let slug = skill.id.as_str();
    (slug.to_lowercase(), slug.to_owned())
}

/// Search matches the slug or description, ignoring case; `query` is lowercase.
fn matches(skill: &Skill, library: &LibrarySnapshot, query: &str) -> bool {
    query.is_empty()
        || skill.id.as_str().to_lowercase().contains(query)
        || library
            .details
            .get(&skill.id)
            .is_some_and(|details| details.description.to_lowercase().contains(query))
}

mod found_here;
mod place_list;
mod plugins;
mod scoped;
pub(crate) use found_here::{FoundRow, found_here};
pub(crate) use place_list::{
    Blank, PlaceCounts, PlaceEntry, PlaceFilter, PlaceList, PlaceStatus, place_list,
};
pub(crate) use plugins::{
    PluginEntry, agent_plugin_skills, library_plugin_skills, library_total, library_twin,
    plugin_counts, plugin_entries, plugin_skills, plugins_sharing,
};
pub(crate) use scoped::{agent_skills, library_folders, searched, workspace_skills};

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
