//! What a place's page lists (ADR 0042): the library skills it holds, the plugin skills loaded
//! there, and the skills found there that are not in library, by slug, as the search and the
//! place pages' filters keep them, with the counts its toolbar shows.

use super::found_here::{FoundRow, found_here};
use super::plugins::{PluginEntry, plugin_skills};
use super::{has_update, matches};
use crate::place::Resolved;
use skillbinder_proto::{AppSnapshot, PresetId, Skill};

/// One entry of a place's list.
#[derive(Debug)]
pub(crate) enum PlaceEntry<'a> {
    /// A library skill the place holds.
    Library(&'a Skill),
    /// A skill a plugin ships, read-only.
    Plugin(PluginEntry<'a>),
    /// A skill found in the place that is not in library, ignored or not.
    Found(FoundRow<'a>),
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
/// Updates off at launch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceFilter {
    pub status: PlaceStatus,
    /// Only skills whose source has a newer version.
    pub updates: bool,
}

/// How many entries each filter would show, after the search. A segment's count applies Updates,
/// and Updates' count applies the segment, as Library's do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceCounts {
    pub all: usize,
    pub on_here: usize,
    pub not_in_library: usize,
    pub ignored: usize,
    pub updates: usize,
}

/// Why a list shows no entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blank {
    /// The search or a filter keeps nothing: "No skills match", with Clear filters.
    NoMatch,
    /// The place has nothing to list: its own empty state.
    Nothing,
}

/// A place's list: its entries and its toolbar's counts.
#[derive(Debug)]
pub(crate) struct PlaceList<'a> {
    pub entries: Vec<PlaceEntry<'a>>,
    pub counts: PlaceCounts,
    /// The search or a filter narrows the list.
    narrowed: bool,
}

impl PlaceList<'_> {
    /// Why the list shows no entry, while it shows none.
    pub(crate) fn blank(&self) -> Option<Blank> {
        match (self.entries.is_empty(), self.narrowed) {
            (false, _) => None,
            (true, true) => Some(Blank::NoMatch),
            (true, false) => Some(Blank::Nothing),
        }
    }

    /// Whether the list starts with the line saying nothing is on there: no library or plugin
    /// skill is, and nothing narrows the list.
    pub(crate) fn nothing_on(&self) -> bool {
        self.counts.on_here == 0 && !self.narrowed
    }
}

/// `place`'s list through the `active` preset, which the lowercase `search` and `filter` narrow.
pub(crate) fn place_list<'a>(
    snapshot: &'a AppSnapshot,
    place: &Resolved<'a>,
    active: Option<&PresetId>,
    search: &str,
    filter: PlaceFilter,
) -> PlaceList<'a> {
    let library = snapshot.library.as_ref();
    let held = place.skills(snapshot, active).into_iter();
    let held = held.filter(|skill| library.is_some_and(|library| matches(skill, library, search)));
    let loaded = plugin_skills(snapshot, place).into_iter();
    let loaded = loaded.filter(|entry| entry.matches(search));
    let found = found_here(snapshot, place).into_iter();
    let found = found.filter(|row| row.matches(search));
    let mut entries: Vec<PlaceEntry<'a>> = held
        .map(PlaceEntry::Library)
        .chain(loaded.map(PlaceEntry::Plugin))
        .chain(found.map(PlaceEntry::Found))
        .collect();
    entries.sort_by_cached_key(PlaceEntry::order);
    let counts = PlaceCounts::of(snapshot, &entries, filter);
    // A page with nothing to list keeps its own empty state, whatever filter carried over to it.
    let narrowed = !search.is_empty() || (filter.narrows() && !entries.is_empty());
    entries.retain(|entry| filter.keeps(snapshot, entry));
    PlaceList {
        entries,
        counts,
        narrowed,
    }
}

impl PlaceCounts {
    /// How many of `entries` each filter keeps, with `filter`'s segment or Updates applied to
    /// the other.
    fn of(snapshot: &AppSnapshot, entries: &[PlaceEntry<'_>], filter: PlaceFilter) -> Self {
        let count = |filter: PlaceFilter| {
            let kept = entries.iter().filter(|entry| filter.keeps(snapshot, entry));
            kept.count()
        };
        let segment = |status| count(PlaceFilter { status, ..filter });
        Self {
            all: segment(PlaceStatus::All),
            on_here: segment(PlaceStatus::OnHere),
            not_in_library: segment(PlaceStatus::NotInLibrary),
            ignored: segment(PlaceStatus::Ignored),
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
    fn keeps(self, snapshot: &AppSnapshot, entry: &PlaceEntry<'_>) -> bool {
        let (status, update) = match entry {
            PlaceEntry::Library(skill) => (PlaceStatus::OnHere, has_update(snapshot, &skill.id)),
            PlaceEntry::Plugin(_) => (PlaceStatus::OnHere, false),
            PlaceEntry::Found(row) if row.ignored => (PlaceStatus::Ignored, false),
            PlaceEntry::Found(_) => (PlaceStatus::NotInLibrary, false),
        };
        let segment = self.status == PlaceStatus::All || self.status == status;
        segment && (!self.updates || update)
    }
}

impl PlaceEntry<'_> {
    /// What a list sorts by: the slug ignoring case, then a library skill before a plugin's or a
    /// found one of the same slug, and two plugins' skills by plugin name.
    fn order(&self) -> (String, u8, String) {
        match self {
            Self::Library(skill) => (skill.id.as_str().to_lowercase(), 0, String::new()),
            Self::Plugin(entry) => {
                let plugin = entry.plugin.name.clone();
                (entry.skill.slug.to_lowercase(), 1, plugin)
            }
            Self::Found(row) => (row.key.to_owned(), 2, String::new()),
        }
    }
}

#[cfg(test)]
mod tests;
