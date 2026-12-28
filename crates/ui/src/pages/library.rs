//! Library (ADR 0042): the library's skills under the folder tabs in the header, narrowed by the
//! toolbar's search and filters, as rows or grid tiles. A row's place trigger opens the place
//! popover, its warning glyph the review of its copies, and its menu turns it on in the active
//! preset, opens the review of its update, or files it in a folder. The header checks for and
//! runs skill updates, and its Scan for skills, like an empty library's, opens the Import skills
//! dialog. All skills lists the plugins' skills among library skills (ADR 0041), and the Plugins
//! tab lists the plugins themselves.

pub(crate) mod copies;
pub(crate) mod dates;
mod folders;
mod list;
mod reveal;
pub(crate) mod targets;
#[cfg(test)]
mod tests;
pub(crate) mod updates;

pub(crate) use folders::tab_key;
pub(crate) use reveal::reveal;

use crate::dialogs::{DeleteFolder, DialogState, import_skills};
use crate::flash::Flash;
use crate::pages::plugins;
use crate::presets::active_preset;
use crate::shell::Page;
use crate::skill_list::toolbar::{self, Filters, Segment};
use crate::skill_list::{self, Fit};
use crate::snapshot_query::{
    ActiveFilter, FilterCounts, LibraryFilter, Places, Query, filter_counts, library_list,
    plugin_counts,
};
use crate::state::{State, WindowState};
use rune::{Cx, El, col};
use rune_kit::Kit;
use skillbinder_design::page;
use skillbinder_proto::FolderId;

/// The key of the page's column.
const COLUMN: &str = "library";
const SEGMENTS: [(&str, &str, ActiveFilter); 3] = [
    ("All", "all", ActiveFilter::All),
    ("Active", "active", ActiveFilter::Active),
    ("Inactive", "inactive", ActiveFilter::Inactive),
];

/// Which of Library's header tabs shows. Like a folder tab, it lasts the session and is not part
/// of Back and Forward.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum LibraryTab {
    #[default]
    All,
    /// Your plugin agents' plugins (ADR 0041).
    Plugins,
    /// One folder's library skills.
    Folder(FolderId),
}

/// Library's part of the window: its filters, and the folders being edited or dragged. It lasts
/// the session.
#[derive(Default)]
pub(crate) struct LibraryPage {
    pub(crate) tab: LibraryTab,
    pub(crate) filter: LibraryFilter,
    pub(crate) folders: folders::Folders,
    /// The skill Show in Library marks, until the window leaves the page.
    flash: Option<Flash>,
}

impl LibraryPage {
    /// The window left Library: a folder edit ends, and no skill is marked.
    pub(crate) fn leave(&mut self) {
        self.folders.end_edit();
        self.flash = None;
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
        return Page::loading(k);
    };
    let folders = &library.library.folders;
    let tab = match &shown.tab {
        LibraryTab::Folder(id) if !folders.iter().any(|folder| &folder.id == id) => {
            &LibraryTab::All
        }
        tab => tab,
    };
    let title = folders::tabs(s, library, tab, &window.pages, k, cx, layer);
    let actions = vec![updates::control(s, k), import_skills::scan_button(s, k)];
    if tab == &LibraryTab::Plugins {
        return plugins::tab::view(s, window, title, actions, k);
    }
    let tab = match tab {
        LibraryTab::Folder(id) => Some(id),
        LibraryTab::All | LibraryTab::Plugins => None,
    };
    let active = active_preset(&s.snapshot);
    let active_id = active.map_or(&library.library.active_preset, |preset| &preset.id);
    let popover = window.pages.popover.as_ref();
    let search = window.pages.list.query();
    let places = Places::new(&s.snapshot);
    let query = Query {
        folder: tab,
        search: &search,
        filter: shown.filter,
        keep: popover,
    };
    let entries = library_list(&s.snapshot, &places, active_id, query);
    let counts = filter_counts(&s.snapshot, &places, active_id, query);
    let counts = counts.plus(plugin_counts(&s.snapshot, query));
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
        .child(list::view(&listing, &entries, k, layer));
    let menu = window.pages.menu.as_ref();
    let filters = filters(shown.filter, counts);
    Page {
        title: Some(title),
        actions,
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
