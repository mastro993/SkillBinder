//! Library (ADR 0042): the library's skills under the folder tabs in the header, narrowed by the
//! toolbar's search and filters, as rows or grid tiles. A row's place trigger opens the place
//! popover, its warning glyph the review of its copies, and its menu turns it on in the active
//! preset, opens the review of its update, or files it in a folder. The header checks for and
//! runs skill updates, and its Scan for skills, like an empty library's, opens the Import skills
//! dialog. The Plugins tab and the Add menu come with their pages (#338, #335).

pub(crate) mod copies;
pub(crate) mod dates;
mod folders;
mod list;
pub(crate) mod targets;
#[cfg(test)]
mod tests;
pub(crate) mod updates;

pub(crate) use folders::tab_key;

use crate::dialogs::{DeleteFolder, DialogState, import_skills};
use crate::presets::resolved_active;
use crate::shell::Page;
use crate::skill_list::toolbar::{self, Filters, Segment};
use crate::skill_list::{self, Fit};
use crate::snapshot_query::{
    ActiveFilter, FilterCounts, LibraryFilter, Places, Query, filter_counts, library_skills,
};
use crate::state::{State, WindowState};
use rune::{Cx, El, col, text};
use rune_kit::Kit;
use skillbinder_design::{page, tokens::text as style};
use skillbinder_proto::FolderId;

/// The key of the page's column.
const COLUMN: &str = "library";
const SEGMENTS: [(&str, &str, ActiveFilter); 3] = [
    ("All", "all", ActiveFilter::All),
    ("Active", "active", ActiveFilter::Active),
    ("Inactive", "inactive", ActiveFilter::Inactive),
];

/// Library's part of the window: its filters, and the folders being edited or dragged. It lasts
/// the session.
#[derive(Default)]
pub(crate) struct LibraryPage {
    /// The folder tab, or none for All skills.
    pub(crate) tab: Option<FolderId>,
    pub(crate) filter: LibraryFilter,
    pub(crate) folders: folders::Folders,
}

impl LibraryPage {
    /// The window left Library: a folder edit ends.
    pub(crate) fn leave(&mut self) {
        self.folders.end_edit();
    }
}

fn page(s: &mut State) -> Option<&mut LibraryPage> {
    s.window.as_mut().map(|window| &mut window.pages.library)
}

/// Closes the folder menu and asks to delete folder `id`, as the library's `revision` has it.
pub(crate) fn ask_delete(s: &mut State, id: FolderId, revision: String) {
    if let Some(window) = &mut s.window {
        window.pages.menu = None;
        window.dialog = DialogState::DeleteFolder(DeleteFolder::new(id, revision));
    }
}

/// Library: the folder tabs in the header's title slot, the update control at its end, the
/// toolbar, and the list under it.
pub(crate) fn view(
    s: &State,
    window: &WindowState,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> Page {
    let shown = &window.pages.library;
    let Some(library) = &s.snapshot.library else {
        let loading = text("Loading the library…")
            .font(style::BODY_MD)
            .color(k.c.text_muted);
        return Page::plain(loading);
    };
    let presets = &library.library.presets;
    let active = resolved_active(presets, &library.library.active_preset);
    let active_id = active.map_or(&library.library.active_preset, |preset| &preset.id);
    let folders = &library.library.folders;
    let tab = (shown.tab.as_ref()).filter(|id| folders.iter().any(|folder| &folder.id == *id));
    let popover = window.pages.popover.as_ref();
    let search = window.pages.list.query();
    let places = Places::new(&s.snapshot);
    let query = Query {
        folder: tab,
        search: &search,
        filter: shown.filter,
        keep: popover,
    };
    let skills = library_skills(&s.snapshot, &places, active_id, query);
    let counts = filter_counts(&s.snapshot, &places, active_id, query);
    let fit = Fit::of(s, &window.pages.list, COLUMN, cx);
    let listing = list::Listing {
        s,
        popover,
        library,
        places: &places,
        active,
        tab,
        fit,
        narrowed: shown.filter.narrows() || !search.is_empty(),
    };
    let body = col()
        .key(COLUMN)
        .w_full()
        .gap(page::GAP)
        .children(list::notes(&listing, k))
        .child(list::view(&listing, &skills, k, layer));
    let menu = window.pages.menu.as_ref();
    let filters = filters(shown.filter, counts);
    Page {
        title: Some(folders::tabs(s, library, tab, &window.pages, k, cx, layer)),
        actions: vec![updates::control(s, k), import_skills::scan_button(s, k)],
        toolbar: Some(toolbar::view(
            &window.pages.list,
            fit,
            &filters,
            menu,
            k,
            layer,
        )),
        body,
    }
}

/// The All, Active, and Inactive segments and the Updates chip.
fn filters(filter: LibraryFilter, counts: FilterCounts) -> Filters {
    let segments = SEGMENTS.map(|(label, name, segment)| Segment {
        label,
        name,
        count: match segment {
            ActiveFilter::All => counts.all,
            ActiveFilter::Active => counts.active,
            ActiveFilter::Inactive => counts.inactive,
        },
    });
    let chosen = SEGMENTS.iter().position(|(.., on)| *on == filter.active);
    Filters {
        key: "library-filter",
        segments: segments.into(),
        chosen: chosen.unwrap_or_default(),
        pick: |s, index| {
            if let Some(page) = page(s) {
                page.filter.active = SEGMENTS[index].2;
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

/// Clears the search and the filters, keeping the folder tab.
fn clear_filters(s: &mut State) {
    if let Some(page) = page(s) {
        page.filter = LibraryFilter::default();
    }
    skill_list::clear_search(s);
}
