//! What a page's skill list shows (ADR 0042): its profile's library skills, plugin skills (ADR
//! 0041), and found skills that the search and its filters keep, in the order they are listed,
//! with the counts its toolbar shows.

use super::super::library_copies::AgentRow;
use super::plugins::{library_plugin_skills, plugin_counts};
use super::{
    FilterCounts, FoundRow, Here, LibraryFilter, Places, PluginEntry, Query, filter_counts,
    found_here, has_update, library_skills, matching, page_plugin_skills, page_skills,
    workspace_skills,
};
use skillbinder_proto::{AppSnapshot, Folder, PresetId, Skill, SkillId, Workspace, WorkspaceId};

/// Where the picker adds skills.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Workspace(WorkspaceId),
    /// One of your agents' global skill directory, by registry identity.
    Agent(String),
    /// The universal agents' shared global skill directory.
    Universal,
}

/// The page a skill list is drawn for. Every match on it is exhaustive, so a new page fails to
/// compile until it says what it shows.
pub(crate) enum ListProfile<'a> {
    /// Library, on one folder's tab or on All skills.
    Library { folder: Option<&'a Folder> },
    /// A workspace's page.
    Workspace(&'a Workspace),
    /// An agent's or Universal's page: its Agents row, and each of your agents reading its
    /// directory.
    Agents {
        place: Place,
        row: AgentRow,
        ids: Vec<String>,
    },
}

impl ListProfile<'_> {
    /// The card's first line while nothing is on there and nothing is searched (U9): "No skills on
    /// in <place>", with " · No agents here yet" for a workspace that uses no agent. Library has
    /// none.
    pub(crate) fn nothing_on(&self) -> Option<String> {
        match self {
            Self::Library { .. } => None,
            Self::Workspace(workspace) => {
                let line = format!("No skills on in {}", workspace.name);
                Some(if workspace.dirs.is_empty() {
                    format!("{line} · No agents here yet")
                } else {
                    line
                })
            }
            Self::Agents { row, .. } => Some(format!("No skills on in {}", row.name)),
        }
    }

    /// The workspace whose page this is.
    pub(crate) fn workspace(&self) -> Option<&Workspace> {
        match self {
            Self::Workspace(workspace) => Some(workspace),
            Self::Library { .. } | Self::Agents { .. } => None,
        }
    }
}

/// One entry of a skill list. Every match on it is exhaustive, so a new kind of entry fails to
/// compile until it is drawn.
#[derive(Debug)]
pub(crate) enum ListEntry<'a> {
    /// A library skill.
    Library(&'a Skill),
    /// A skill a plugin ships, read-only.
    Plugin(PluginEntry<'a>),
    /// A skill found in the page's place that is not in library, ignored or not.
    Found(FoundRow<'a>),
}

/// The counts a page's toolbar shows, per kind of page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListCounts {
    /// Library's segments and Updates chip.
    Library(FilterCounts),
    Place(PlaceCounts),
}

/// A place page's counts, which follow the search. A segment's count applies Updates, and
/// Updates' count applies the segment, as Library's do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceCounts {
    pub all: usize,
    /// The library and plugin skills on there.
    pub on_here: usize,
    /// The found skills that are not ignored.
    pub not_in_library: usize,
    pub ignored: usize,
    pub updates: usize,
}

/// Which entries a place page's segment keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PlaceStatus {
    #[default]
    All,
    /// The library and plugin skills on there.
    OnHere,
    /// The found skills that are not ignored.
    NotInLibrary,
    /// The ignored found skills.
    Ignored,
}

/// The place pages' filters, which every place page shares and which last the session: All with
/// Updates off at launch (L5, A6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceFilter {
    pub status: PlaceStatus,
    /// Only skills whose source has a newer version.
    pub updates: bool,
}

/// Why a list shows no entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blank {
    /// The search or a filter keeps nothing: "No skills match", with Clear filters.
    NoMatch,
    /// The page has nothing to list: its own empty state.
    Nothing,
}

/// A page's list: its entries and its toolbar's counts.
#[derive(Debug)]
pub(crate) struct ListModel<'a> {
    pub entries: Vec<ListEntry<'a>>,
    pub counts: ListCounts,
    /// The search or a filter narrows the list.
    narrowed: bool,
}

impl ListModel<'_> {
    /// Why the list shows no entry, while it shows none.
    pub(crate) fn blank(&self) -> Option<Blank> {
        if !self.entries.is_empty() {
            return None;
        }
        Some(if self.narrowed {
            Blank::NoMatch
        } else {
            Blank::Nothing
        })
    }

    /// Whether a place page's list starts with the line saying nothing is on there: no library
    /// or plugin skill is, and nothing narrows the list (U9, A5).
    pub(crate) fn nothing_on(&self) -> bool {
        let none = match self.counts {
            ListCounts::Library(_) => false,
            ListCounts::Place(counts) => counts.on_here == 0,
        };
        none && !self.narrowed
    }
}

/// What narrows a list: the search, and Library's filters.
#[derive(Clone, Copy)]
pub(crate) struct ListQuery<'a> {
    /// The search, lowercase and trimmed.
    pub search: &'a str,
    /// Library's filters, which only Library applies.
    pub library: LibraryFilter,
    /// The place pages' filters, which only they apply.
    pub place: PlaceFilter,
    /// A skill Library lists even when its filters would leave it out: the one whose popover is
    /// open.
    pub keep: Option<&'a SkillId>,
}

/// The list `profile`'s page shows through the `active` preset, narrowed by `query`.
pub(crate) fn skill_list<'a>(
    snapshot: &'a AppSnapshot,
    places: &Places<'_>,
    profile: &ListProfile<'_>,
    active: Option<&PresetId>,
    query: ListQuery<'_>,
) -> ListModel<'a> {
    match profile {
        ListProfile::Library { folder } => {
            let library = Query {
                folder: folder.map(|folder| &folder.id),
                search: query.search,
                filter: query.library,
                keep: query.keep,
            };
            library_list(snapshot, places, active, library)
        }
        ListProfile::Workspace(workspace) => place_list(
            snapshot,
            workspace_skills(snapshot, workspace),
            Vec::new(),
            Here::Workspace(&workspace.id),
            query.search,
            query.place,
        ),
        ListProfile::Agents { ids, .. } => place_list(
            snapshot,
            page_skills(snapshot, active, ids),
            page_plugin_skills(snapshot, profile),
            Here::Agents(ids),
            query.search,
            query.place,
        ),
    }
}

/// Library's list of library and plugin skills, by name, and none without an `active` preset.
fn library_list<'a>(
    snapshot: &'a AppSnapshot,
    places: &Places<'_>,
    active: Option<&PresetId>,
    query: Query<'_>,
) -> ListModel<'a> {
    let (entries, counts) = active.map_or_else(Default::default, |active| {
        let mut entries: Vec<ListEntry<'a>> = library_skills(snapshot, places, active, query)
            .into_iter()
            .map(ListEntry::Library)
            .chain(
                library_plugin_skills(snapshot, query)
                    .into_iter()
                    .map(ListEntry::Plugin),
            )
            .collect();
        // Stable, so the skill whose popover is open keeps its place.
        entries.sort_by_cached_key(ListEntry::order);
        let counts = filter_counts(snapshot, places, active, query);
        (entries, counts.plus(plugin_counts(snapshot, query)))
    });
    ListModel {
        entries,
        counts: ListCounts::Library(counts),
        narrowed: query.filter.narrows() || !query.search.is_empty(),
    }
}

/// A place page's list: the library skills `held` there, the plugin skills `loaded` there, and
/// the skills found `here` that the lowercase `search` and `filter` keep, by slug.
fn place_list<'a>(
    snapshot: &'a AppSnapshot,
    held: Vec<&'a Skill>,
    loaded: Vec<PluginEntry<'a>>,
    here: Here<'_>,
    search: &str,
    filter: PlaceFilter,
) -> ListModel<'a> {
    let found = found_here(snapshot, here)
        .into_iter()
        .filter(|row| row.matches(search));
    let mut entries: Vec<ListEntry<'a>> = matching(snapshot, held, search)
        .into_iter()
        .map(ListEntry::Library)
        .chain(
            loaded
                .into_iter()
                .filter(|entry| entry.matches(search))
                .map(ListEntry::Plugin),
        )
        .chain(found.map(ListEntry::Found))
        .collect();
    entries.sort_by_cached_key(ListEntry::order);
    let counts = PlaceCounts::of(snapshot, &entries, filter);
    // A page with nothing to list keeps its own empty state, whatever filter carried over to it.
    let narrowed = !search.is_empty() || (filter.narrows() && !entries.is_empty());
    entries.retain(|entry| filter.keeps(snapshot, entry));
    ListModel {
        entries,
        counts: ListCounts::Place(counts),
        narrowed,
    }
}

impl PlaceCounts {
    /// How many of `entries` each of a place page's filters keeps, with the other one, `filter`'s
    /// segment or Updates, applied.
    fn of(snapshot: &AppSnapshot, entries: &[ListEntry<'_>], filter: PlaceFilter) -> Self {
        let count = |filter: PlaceFilter| {
            entries
                .iter()
                .filter(|entry| filter.keeps(snapshot, entry))
                .count()
        };
        let segment = |status| PlaceFilter {
            status,
            updates: filter.updates,
        };
        Self {
            all: count(segment(PlaceStatus::All)),
            on_here: count(segment(PlaceStatus::OnHere)),
            not_in_library: count(segment(PlaceStatus::NotInLibrary)),
            ignored: count(segment(PlaceStatus::Ignored)),
            updates: count(PlaceFilter {
                updates: true,
                ..filter
            }),
        }
    }
}

impl PlaceFilter {
    /// A segment or Updates narrows the list.
    fn narrows(self) -> bool {
        self.status != PlaceStatus::All || self.updates
    }

    /// The segment and Updates keep `entry`. A plugin skill or a found skill never has an update.
    fn keeps(self, snapshot: &AppSnapshot, entry: &ListEntry<'_>) -> bool {
        let segment = match (self.status, entry) {
            (PlaceStatus::All, _)
            | (PlaceStatus::OnHere, ListEntry::Library(_) | ListEntry::Plugin(_))
            | (PlaceStatus::NotInLibrary, ListEntry::Found(FoundRow { ignored: false, .. }))
            | (PlaceStatus::Ignored, ListEntry::Found(FoundRow { ignored: true, .. })) => true,
            (PlaceStatus::OnHere, ListEntry::Found(_))
            | (
                PlaceStatus::NotInLibrary | PlaceStatus::Ignored,
                ListEntry::Library(_) | ListEntry::Plugin(_),
            )
            | (PlaceStatus::NotInLibrary, ListEntry::Found(FoundRow { ignored: true, .. }))
            | (PlaceStatus::Ignored, ListEntry::Found(FoundRow { ignored: false, .. })) => false,
        };
        let update = match entry {
            ListEntry::Library(skill) => has_update(snapshot, &skill.id),
            ListEntry::Plugin(_) | ListEntry::Found(_) => false,
        };
        segment && (!self.updates || update)
    }
}

impl ListEntry<'_> {
    /// The library skill the entry draws; a plugin skill or a found skill is none.
    pub(crate) fn skill(&self) -> Option<&SkillId> {
        match self {
            Self::Library(skill) => Some(&skill.id),
            Self::Plugin(_) | Self::Found(_) => None,
        }
    }

    /// What a list sorts by: the slug ignoring case, then a library skill before a plugin's or a
    /// found one of the same slug, and two plugins' skills by plugin name.
    fn order(&self) -> (String, u8, String) {
        match self {
            Self::Library(skill) => (skill.id.as_str().to_lowercase(), 0, String::new()),
            Self::Plugin(entry) => (
                entry.skill.slug.to_lowercase(),
                1,
                entry.plugin.name.clone(),
            ),
            Self::Found(row) => (row.key.to_owned(), 2, String::new()),
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
