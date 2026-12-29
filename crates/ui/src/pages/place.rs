//! A place's page (ADR 0007, 0036, 0042): a workspace's, one of your agents', or Universal's. It
//! lists the library skills on there among the plugin skills loaded there and the skills found
//! there that are not in library, by slug, on the skill list every page shares. Its header names
//! the place and its folder, and an agent's the preset every change is saved to. With nothing to
//! list it shows its own empty state.

mod add;
mod agents_menu;
mod end;
mod found;
mod head;
mod ignoring;
mod marks;
#[cfg(test)]
mod tests;

pub(crate) use head::icon as place_icon;

use crate::flash::Flash;
use crate::place::{Place, Resolved};
use crate::presets::active_preset;
use crate::shell::Page;
use crate::skill_list::item::{self, Item};
use crate::skill_list::toolbar::{self, Filters, Segment};
use crate::skill_list::{self, Fit, plugin_item, skill_menu};
use crate::snapshot_query::{
    Blank, Entry, PlaceCounts, PlaceEntry, PlaceFilter, PlaceList, PlaceStatus, place_list,
    plugin_skills, plugins_sharing,
};
use crate::state::{State, WindowState};
use rune::{Cx, El, col, el, text};
use rune_kit::{Kit, ListRow};
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::notice::page_notice;
use skillbinder_design::page;
use skillbinder_design::status_glyph::Status;
use skillbinder_design::tokens::{icon as glyph, text as style};
use skillbinder_proto::{LibrarySnapshot, LibraryView, Plugin, Skill, SkillId};
use std::collections::BTreeMap;

/// The key of the page's column.
const COLUMN: &str = "place";
const SEGMENTS: [(&str, &str, PlaceStatus); 4] = [
    ("All", "all", PlaceStatus::All),
    ("On here", "on-here", PlaceStatus::OnHere),
    (
        "Not in library",
        "not-in-library",
        PlaceStatus::NotInLibrary,
    ),
    ("Ignored", "ignored", PlaceStatus::Ignored),
];

/// The place pages' part of the window. One filter for every place's page, which lasts the
/// session.
#[derive(Default)]
pub(crate) struct PlacePage {
    pub(crate) filter: PlaceFilter,
    /// The found skill whose row flashes, once Stop ignoring brought it back.
    flash: Option<Flash>,
}

impl PlacePage {
    /// The window left the page.
    pub(crate) fn leave(&mut self) {
        self.flash = None;
    }
}

fn page(s: &mut State) -> Option<&mut PlacePage> {
    s.window.as_mut().map(|window| &mut window.pages.place)
}

/// What the page's rows share, worked out once per frame.
struct Listing<'a> {
    s: &'a State,
    at: &'a Place,
    place: &'a Resolved<'a>,
    library: &'a LibrarySnapshot,
    /// The folders the place holds skills in.
    folders: Vec<Entry>,
    /// The plugins shipping each library skill's slug too, among the plugin skills loaded here.
    sharing: BTreeMap<&'a SkillId, Vec<&'a Plugin>>,
    fit: Fit,
}

impl Listing<'_> {
    /// Whether nothing on the page changes the place now: anything blocks, or the workspace's
    /// folder is missing.
    fn inert(&self) -> bool {
        self.s.gate.blocked(&self.s.snapshot) || self.place.missing()
    }
}

/// The page of the place `at`, blank once it is gone.
pub(crate) fn view(
    s: &State,
    window: &WindowState,
    at: &Place,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> Page {
    let Some(library) = &s.snapshot.library else {
        return Page::loading(k);
    };
    let Some(place) = Resolved::of(&s.snapshot, at) else {
        return Page::plain(el());
    };
    let active = active_preset(&s.snapshot);
    let filter = window.pages.place.filter;
    let search = window.pages.list.query();
    let active_id = active.map(|preset| &preset.id);
    let list = place_list(&s.snapshot, &place, active_id, &search, filter);
    let fit = Fit::of(s, &window.pages.list, COLUMN, cx);
    let listing = Listing {
        s,
        at,
        place: &place,
        library,
        folders: place.folders(&s.snapshot),
        sharing: plugins_sharing(&s.snapshot, plugin_skills(&s.snapshot, &place)),
        fit,
    };
    let blank = list.blank();
    let shown = match blank {
        None => entries(&listing, &list, k, layer),
        Some(Blank::NoMatch) => skill_list::no_match(clear_filters, k),
        Some(Blank::Nothing) => nothing(s, at, &place, k),
    };
    let body = col()
        .key(COLUMN)
        .w_full()
        .gap(page::GAP)
        .children(missing_note(&place, k))
        .children(skill_list::update_outcome(s, k))
        .child(shown);
    let toolbar = (blank != Some(Blank::Nothing)).then(|| {
        let menu = window.pages.menu.as_ref();
        let filters = filters(filter, list.counts);
        toolbar::view(&window.pages.list, fit, &filters, menu, k, layer)
    });
    let preset = head::preset(&place, active, k);
    let add = add::split(s, at, &place, k, layer);
    let actions = preset.into_iter().chain([add]).collect();
    Page {
        title: Some(head::title(s, &place, k)),
        actions,
        toolbar,
        body,
    }
}

/// The note over a workspace's page while its folder is missing.
fn missing_note(place: &Resolved, k: &Kit) -> Option<El> {
    place.missing().then(|| {
        let line = "The workspace folder is missing.";
        page_notice("workspace-missing", Status::Warning, line, k)
    })
}

/// The status segments and the Updates chip.
fn filters(filter: PlaceFilter, counts: PlaceCounts) -> Filters {
    let segments = SEGMENTS.map(|(label, name, status)| Segment {
        label,
        name,
        count: match status {
            PlaceStatus::All => counts.all,
            PlaceStatus::OnHere => counts.on_here,
            PlaceStatus::NotInLibrary => counts.not_in_library,
            PlaceStatus::Ignored => counts.ignored,
        },
    });
    let chosen = SEGMENTS.iter().position(|(.., on)| *on == filter.status);
    Filters {
        key: "place-filter",
        segments: segments.into(),
        chosen: chosen.unwrap_or_default(),
        pick: |s, index| {
            if let Some(page) = page(s) {
                page.filter.status = SEGMENTS[index].2;
            }
        },
        updates: (filter.updates, counts.updates),
        toggle_updates: |s| {
            if let Some(page) = page(s) {
                page.filter.updates = !page.filter.updates;
            }
        },
    }
}

/// Clears the search and the place pages' filters.
fn clear_filters(s: &mut State) {
    if let Some(page) = page(s) {
        page.filter = PlaceFilter::default();
    }
    skill_list::clear_search(s);
}

/// The list's entries: in List, after a line saying nothing is on there while nothing is.
fn entries(listing: &Listing, list: &PlaceList, k: &Kit, layer: &mut Vec<El>) -> El {
    let layout = listing.fit.layout;
    let first =
        (layout == LibraryView::List && list.nothing_on()).then(|| nothing_on(listing.place, k));
    let entries = list.entries.iter().map(|entry| match entry {
        PlaceEntry::Library(skill) => library_item(listing, skill, k, layer),
        PlaceEntry::Plugin(entry) => plugin_item::view(entry, layout, k),
        PlaceEntry::Found(row) => found::view(listing, row, k),
    });
    skill_list::frame(layout, first.into_iter().chain(entries).collect(), k)
}

/// "No skills on in <place>", and for a workspace that uses no agent that none is there yet.
fn nothing_on(place: &Resolved, k: &Kit) -> El {
    let line = format!("No skills on in {}", place.name());
    let line = match place {
        Resolved::Workspace(workspace) if workspace.dirs.is_empty() => {
            format!("{line} · No agents here yet")
        }
        Resolved::Workspace(_) | Resolved::Agents { .. } => line,
    };
    let shown = text(line.as_str())
        .key("nothing-on")
        .font(style::BODY_SM)
        .color(k.c.text_muted);
    ListRow::new(line)
        .key("page-nothing-on")
        .title_with(move |_, _| shown)
        .build(k)
}

/// A library skill on there. A workspace's rows have the skill's menu, without Library's item for
/// the active preset.
fn library_item(listing: &Listing, skill: &Skill, k: &Kit, layer: &mut Vec<El>) -> El {
    let (s, fit) = (listing.s, listing.fit);
    let plugins = listing
        .sharing
        .get(&skill.id)
        .map_or(&[][..], Vec::as_slice);
    let also_in = plugin_item::also_in(&skill.id, plugins, false, k);
    let shown = Item {
        skill,
        faded: false,
        marks: marks::view(listing, skill, k)
            .into_iter()
            .chain(also_in)
            .collect(),
        described: plugin_item::also_in_line(plugins),
        folder: None,
        end: end::view(listing, skill, k, layer),
    };
    let drawn = item::view(s, shown, fit, k);
    match listing.place {
        Resolved::Workspace(_) => skill_menu::wrap(s, skill, None, fit.layout, drawn, k, layer),
        Resolved::Agents { .. } => drawn,
    }
}

/// The place's own empty state: nothing is on or found there.
fn nothing(s: &State, at: &Place, place: &Resolved, k: &Kit) -> El {
    let icon = head::icon(s, place, glyph::LG, k);
    let empty = match place {
        Resolved::Workspace(workspace) => {
            let title = format!("No skills in {}", workspace.name);
            let empty = EmptyState::media("workspace-empty", icon, title);
            match workspace.dirs.is_empty() {
                true => empty.description("No agents here yet"),
                false => empty,
            }
        }
        Resolved::Agents { row, .. } => {
            let title = format!("No skills on for {}", row.name);
            EmptyState::media("agent-empty", icon, title)
        }
    };
    empty.action(add::button(s, at, place, k)).build(k)
}
