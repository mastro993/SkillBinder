//! Library (ADR 0042): the library's skills under the folder tabs in the header, narrowed by the
//! toolbar's search and filters, as rows or grid tiles. A row's place trigger opens the place
//! popover, its warning glyph the review of its copies, and its menu turns it on in the active
//! preset or files it in a folder. The header checks for and runs skill updates, and its Scan for
//! skills, like an empty library's, opens the Import skills dialog. The Plugins tab, the Add
//! menu, and a row's Update come with their pages (#338, #335, #333).

pub(crate) mod copies;
pub(crate) mod dates;
mod folders;
mod list;
mod marks;
mod skill_menu;
pub(crate) mod targets;
#[cfg(test)]
mod tests;
mod toolbar;
pub(crate) mod updates;

pub(crate) use folders::tab_key;

use crate::dialogs::{DeleteFolder, DialogState, import_skills};
use crate::presets::resolved_active;
use crate::shell::Page;
use crate::snapshot_query::{LibraryFilter, Places, Query, filter_counts, library_skills};
use crate::state::State;
use rune::{Cx, El, PointerPress, TextEdit, col, text};
use rune_kit::Kit;
use skillbinder_design::library::FOLD_SEGMENTS;
use skillbinder_design::{page, tokens::text as style};
use skillbinder_proto::{AppSnapshot, FolderId, LibraryView, SkillId};

/// Library's part of the window: what narrows the list, the open menu or popover, and the
/// folders being edited or dragged. It lasts the session.
#[derive(Default)]
pub(crate) struct LibraryPage {
    pub(crate) search: TextEdit,
    /// The folder tab, or none for All skills.
    pub(crate) tab: Option<FolderId>,
    pub(crate) filter: LibraryFilter,
    /// The layout just picked, until the saved preference holds it.
    layout: Option<LibraryView>,
    pub(crate) folders: folders::Folders,
    menu: Option<Menu>,
    /// The skill whose place popover is open.
    pub(crate) popover: Option<SkillId>,
}

/// The menu open on the page.
enum Menu {
    /// A folder tab's, at the pointer.
    Folder(FolderId, PointerPress),
    /// A skill's, at the pointer, with its Move to folder submenu open or not.
    Skill {
        id: SkillId,
        at: PointerPress,
        moving: bool,
    },
    /// The toolbar's filters, folded into one menu on a narrow page.
    Filters,
}

impl LibraryPage {
    /// Follows `snapshot`: a popover or menu whose skill is gone closes, and a picked layout the
    /// preference holds stops standing in for it.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        let listed = |id: &SkillId| {
            let library = snapshot.library.as_ref();
            library.is_some_and(|library| library.library.skills.iter().any(|s| &s.id == id))
        };
        if self.popover.as_ref().is_some_and(|id| !listed(id)) {
            self.popover = None;
        }
        if matches!(&self.menu, Some(Menu::Skill { id, .. }) if !listed(id)) {
            self.menu = None;
        }
        if self.layout == Some(snapshot.preferences.library_view) {
            self.layout = None;
        }
    }

    /// The window left Library: its popover and menus close and a folder edit ends.
    pub(crate) fn leave(&mut self) {
        self.popover = None;
        self.menu = None;
        self.folders.end_edit();
    }

    fn layout(&self, snapshot: &AppSnapshot) -> LibraryView {
        self.layout.unwrap_or(snapshot.preferences.library_view)
    }
}

fn page(s: &mut State) -> Option<&mut LibraryPage> {
    s.window.as_mut().map(|window| &mut window.pages.library)
}

fn close_menu(s: &mut State) {
    if let Some(page) = page(s) {
        page.menu = None;
    }
}

/// Closes the folder menu and asks to delete folder `id`, as the library's `revision` has it.
pub(crate) fn ask_delete(s: &mut State, id: FolderId, revision: String) {
    if let Some(window) = &mut s.window {
        window.pages.library.menu = None;
        window.dialog = DialogState::DeleteFolder(DeleteFolder::new(id, revision));
    }
}

/// Library: the folder tabs in the header's title slot, the update control at its end, the
/// toolbar, and the list under it.
pub(crate) fn view(
    s: &State,
    shown: &LibraryPage,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> Page {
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
    let search = shown.search.text.trim().to_lowercase();
    let places = Places::new(&s.snapshot);
    let query = Query {
        folder: tab,
        search: &search,
        filter: shown.filter,
        keep: shown.popover.as_ref(),
    };
    let skills = library_skills(&s.snapshot, &places, active_id, query);
    let counts = filter_counts(&s.snapshot, &places, active_id, query);
    let width = cx
        .layout_size("library")
        .map_or(page::COLUMN, |[width, _]| width);
    let layout = shown.layout(&s.snapshot);
    let (narrow, tags) = list::Listing::fit(layout, width);
    let listing = list::Listing {
        s,
        shown,
        library,
        places: &places,
        active,
        tab,
        narrow,
        tags,
        layout,
    };
    let bar = toolbar::Bar {
        shown,
        counts,
        layout: listing.layout,
        folded: width < FOLD_SEGMENTS,
    };
    let body = col()
        .key("library")
        .w_full()
        .gap(page::GAP)
        .children(list::notes(&listing, k))
        .child(list::view(&listing, &skills, k, layer));
    Page {
        title: Some(folders::tabs(s, library, tab, shown, k, cx, layer)),
        actions: vec![updates::control(s, k), import_skills::scan_button(s, k)],
        toolbar: Some(toolbar::view(&bar, k, layer)),
        body,
    }
}
