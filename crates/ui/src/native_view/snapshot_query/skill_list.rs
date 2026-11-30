//! What a page's skill list shows (ADR 0042): its profile's library skills and found skills that
//! the search and its filters keep, in the order they are listed, with the counts its toolbar
//! shows.

use super::super::skill_list::ListProfile;
use super::{
    FilterCounts, FoundRow, Here, LibraryFilter, Places, Query, filter_counts, found_here,
    library_skills, matching, page_skills, workspace_skills,
};
use skillbinder_proto::{AppSnapshot, PresetId, Skill, SkillId};

/// One entry of a skill list. Every match on it is exhaustive, so a new kind of entry fails to
/// compile until it is drawn.
#[derive(Debug)]
pub(crate) enum ListEntry<'a> {
    /// A library skill.
    Library(&'a Skill),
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

/// A place page's counts, which follow the search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceCounts {
    /// The library skills on there.
    pub on_here: usize,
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
    /// skill is, and nothing narrows the list (U9, A5).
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
            Here::Workspace(&workspace.id),
            query.search,
        ),
        ListProfile::Agents { ids, .. } => place_list(
            snapshot,
            page_skills(snapshot, active, ids),
            Here::Agents(ids),
            query.search,
        ),
    }
}

/// Library's list, by name, and none without an `active` preset.
fn library_list<'a>(
    snapshot: &'a AppSnapshot,
    places: &Places<'_>,
    active: Option<&PresetId>,
    query: Query<'_>,
) -> ListModel<'a> {
    let (entries, counts) = active.map_or_else(Default::default, |active| {
        let shown = library_skills(snapshot, places, active, query);
        let entries = shown.into_iter().map(ListEntry::Library).collect();
        (entries, filter_counts(snapshot, places, active, query))
    });
    ListModel {
        entries,
        counts: ListCounts::Library(counts),
        narrowed: query.filter.narrows() || !query.search.is_empty(),
    }
}

/// A place page's list: the library skills `held` there and the skills found `here` that the
/// lowercase `search` keeps, by slug.
fn place_list<'a>(
    snapshot: &'a AppSnapshot,
    held: Vec<&'a Skill>,
    here: Here<'_>,
    search: &str,
) -> ListModel<'a> {
    let held = matching(snapshot, held, search);
    let counts = PlaceCounts {
        on_here: held.len(),
    };
    let found = found_here(snapshot, here)
        .into_iter()
        .filter(|row| row.matches(search));
    let mut entries: Vec<ListEntry<'a>> = held
        .into_iter()
        .map(ListEntry::Library)
        .chain(found.map(ListEntry::Found))
        .collect();
    // Stable, so a library skill stays before a found one of the same slug.
    entries.sort_by_cached_key(ListEntry::order);
    ListModel {
        entries,
        counts: ListCounts::Place(counts),
        narrowed: !search.is_empty(),
    }
}

impl ListEntry<'_> {
    /// The slug a place page's list sorts by, ignoring case.
    fn order(&self) -> String {
        match self {
            Self::Library(skill) => skill.id.as_str().to_lowercase(),
            Self::Found(row) => row.key.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
