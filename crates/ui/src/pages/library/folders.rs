//! The tabs in Library's header: All skills, Plugins, then the folders in their order. A click
//! chooses a tab. A double-click renames a folder in place: Enter saves, and Escape or leaving
//! the field cancels. Dragging a tab along the strip moves it, and releasing it saves the order.
//! Add folder names a new folder in place. A tab's menu renames or deletes its folder. Every
//! save is the window's short work, refused while anything blocks.

use super::{LibraryTab, ask_delete, page};
use crate::name_field::NameField;
use crate::pages::{Menu, Pages, close_menu, open_menu};
use crate::place_popover;
use crate::reorder::{Reorder, Span};
use crate::short_work;
use crate::snapshot_query::library_folders;
use crate::state::State;
use rune::{Cx, Drag, El, Phase, TextEdit, Tx, el, row};
use rune_kit::{IconButton, IconButtonVariant, Kit, MenuItem, context_menu};
use skillbinder_design::header_tab::{TabState, counted_header_tab, header_tab, tab_divider};
use skillbinder_design::icons::{DELETE, PENCIL_EDIT, PLUS, PUZZLE};
use skillbinder_design::library::{FOLDER_FIELD_WIDTH, TILE_GAP};
use skillbinder_design::tokens::opacity;
use skillbinder_proto::{Folder, FolderId, LibrarySnapshot, OrganizationChange};

/// The folders being named, created, or dragged.
#[derive(Default)]
pub(crate) struct Folders {
    edit: Option<Edit>,
    name: TextEdit,
    /// The folder being created, by name, until the library holds it.
    creating: Option<String>,
    order: Reorder<FolderId>,
}

/// What the name field names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Edit {
    Create,
    Rename(FolderId),
}

impl Edit {
    /// What takes keyboard focus back once the field closes: the renamed tab, or Add folder.
    fn returns_to(&self) -> String {
        match self {
            Self::Create => "folder-create".to_owned(),
            Self::Rename(id) => tab_key(Some(id)),
        }
    }
}

impl Folders {
    pub(super) fn end_edit(&mut self) {
        self.edit = None;
    }
}

/// The key of a folder tab, or of All skills.
pub(crate) fn tab_key(tab: Option<&FolderId>) -> String {
    tab.map_or_else(|| "folder-all".to_owned(), |id| format!("folder-{id}"))
}

/// The tab strip: All skills, Plugins, a divider, the folders, then the name field or Add folder.
pub(super) fn tabs(
    s: &State,
    library: &LibrarySnapshot,
    tab: &LibraryTab,
    pages: &Pages,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> El {
    let stored = library_folders(library);
    let ids: Vec<FolderId> = stored.iter().map(|folder| folder.id.clone()).collect();
    // A drag needs every stored tab's place: while one is a name field, or before the first
    // layout, there is none, and a drag would save an order short of that folder.
    let spans: Option<Vec<(FolderId, Span)>> = ids
        .iter()
        .map(|id| Some((id.clone(), Span::across(cx.layout(&tab_key(Some(id)))?))))
        .collect();
    let folders = &pages.library.folders;
    let tabs = folders.order.order(&ids).into_iter().filter_map(|id| {
        let folder = stored.iter().find(|folder| folder.id == id)?;
        let renaming = Edit::Rename(id.clone());
        if folders.edit.as_ref() == Some(&renaming) {
            return Some(field(&folders.name, &renaming, k));
        }
        let slot = cx.layout(&tab_key(Some(&id))).map_or(0.0, |rect| rect[0]);
        let offset = folders.order.offset(&id, slot);
        let chosen = tab == &LibraryTab::Folder(id.clone());
        let drawn = folder_tab(folder, chosen, spans.clone(), k).offset(offset, 0.0);
        let drawn = folders.order.grabbed(&id, drawn);
        Some(menu(
            s,
            library,
            folder,
            drawn,
            pages.menu.as_ref(),
            k,
            layer,
        ))
    });
    // Folder names are unique, so once the snapshot holds the name the stored tab replaces it.
    let saving = folders
        .creating
        .as_ref()
        .filter(|name| stored.iter().all(|folder| folder.name != name.trim()));
    let creating = saving.map(|name| {
        tab_button(name, LibraryTab::All, false, k)
            .key("folder-creating")
            .opacity(opacity::DISABLED)
    });
    let end = match folders.edit {
        Some(Edit::Create) => field(&folders.name, &Edit::Create, k),
        _ => IconButton::new(&PLUS)
            .variant(IconButtonVariant::GhostMuted)
            .label("Add folder")
            .help("Add folder")
            .aria_disabled(s.gate.blocked(&s.snapshot))
            .on_press(start_create)
            .build(k)
            .key("folder-create"),
    };
    let strip = row()
        .key("folder-tabs")
        .role("tablist")
        .label("Folders")
        .gap(TILE_GAP)
        .items_center()
        .child(
            tab_button("All skills", LibraryTab::All, tab == &LibraryTab::All, k)
                .key(tab_key(None)),
        )
        .child(plugins_tab(s, tab == &LibraryTab::Plugins, k))
        .child(tab_divider(k))
        .children(tabs)
        .children(creating)
        .child(end);
    // Past the title slot's width the strip scrolls sideways; Tab and the name field bring what
    // they focus into view.
    el().key("folder-strip")
        .scroll_x()
        .w_full()
        .min_w(0.0)
        .child(strip)
}

/// A tab: the chosen one filled, the others ghost.
fn tab_button(name: &str, tab: LibraryTab, selected: bool, k: &Kit) -> El {
    header_tab(name, tab_state(selected), choose(tab), k)
}

/// The Plugins tab, with the puzzle glyph and the number of plugins; it shows with no plugin agent
/// chosen too.
fn plugins_tab(s: &State, selected: bool, k: &Kit) -> El {
    let count = ("library-plugins-count", s.snapshot.plugins.plugins.len());
    let choose = choose(LibraryTab::Plugins);
    counted_header_tab("Plugins", &PUZZLE, count, tab_state(selected), choose, k)
        .key("library-plugins")
}

fn tab_state(selected: bool) -> TabState {
    match selected {
        true => TabState::Selected,
        false => TabState::Idle,
    }
}

/// Choosing `tab`, which closes the place popover.
fn choose(tab: LibraryTab) -> impl Fn(&mut State, &mut Tx) + 'static {
    move |s: &mut State, _: &mut Tx| {
        if let Some(page) = page(s) {
            page.tab = tab.clone();
        }
        place_popover::close(s);
    }
}

/// A folder's tab, which a double-click renames and a drag moves among the `spans` the tabs
/// lie at, when every tab has one.
fn folder_tab(
    folder: &Folder,
    selected: bool,
    spans: Option<Vec<(FolderId, Span)>>,
    k: &Kit,
) -> El {
    let (id, name) = (folder.id.clone(), folder.name.clone());
    tab_button(&folder.name, LibraryTab::Folder(id.clone()), selected, k)
        .key(tab_key(Some(&folder.id)))
        .on_drag(move |s: &mut State, drag: &mut Drag, tx: &mut Tx| {
            if drag.phase == Phase::Down && drag.clicks >= 2 {
                start_rename(s, &id, &name, tx);
                return;
            }
            drag_tab(s, &id, drag, spans.as_deref());
        })
}

/// The tab's part in a drag: it starts the drag, follows the pointer, and saves the order the
/// release leaves, unless the drag was cancelled, anything blocks, or a tab has no place.
fn drag_tab(s: &mut State, id: &FolderId, drag: &Drag, spans: Option<&[(FolderId, Span)]>) {
    let blocked = s.gate.blocked(&s.snapshot);
    let Some(page) = page(s) else {
        return;
    };
    let order = &mut page.folders.order;
    let saved = match (drag.phase, spans) {
        (Phase::Down, Some(spans)) if !blocked => {
            order.start(id.clone(), spans.to_vec());
            None
        }
        (Phase::Down, _) => None,
        (Phase::Move, _) => {
            order.follow(drag.dx);
            None
        }
        (Phase::Up, _) => order.release(drag.cancelled || drag.escaped),
    };
    if let Some(order) = saved {
        let client = s.svc.client.clone();
        let change = OrganizationChange::ReorderFolders { order };
        let saving = async move { client.change_organization(change).await };
        if !short_work::run(s, saving, |s, _| settle(s)) {
            settle(s);
        }
    }
}

fn settle(s: &mut State) {
    if let Some(page) = page(s) {
        page.folders.order.settle();
    }
}

/// The folder's tab inside its menu: Rename, then Delete….
fn menu(
    s: &State,
    library: &LibrarySnapshot,
    folder: &Folder,
    tab: El,
    open: Option<&Menu>,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let id = folder.id.clone();
    let opened = id.clone();
    let tab = tab.on_secondary_press(move |s: &mut State, press, _: &mut Tx| {
        open_menu(s, Menu::Folder(opened.clone(), press));
    });
    let at = match open {
        Some(Menu::Folder(open, at)) if open == &folder.id => Some(*at),
        _ => None,
    };
    let (renamed, name) = (id.clone(), folder.name.clone());
    let revision = library.revision.clone();
    let blocked = s.gate.blocked(&s.snapshot);
    context_menu(format!("folder-menu-{id}"), tab, at)
        .item(
            MenuItem::new("Rename")
                .key("folder-rename")
                .icon(&PENCIL_EDIT)
                .aria_disabled(blocked)
                .on_select_tx(move |s: &mut State, tx: &mut Tx| {
                    start_rename(s, &renamed, &name, tx);
                }),
        )
        .separator()
        .item(
            MenuItem::new("Delete…")
                .key("folder-delete")
                .icon(&DELETE)
                .danger(true)
                .on_select(move |s: &mut State| ask_delete(s, id.clone(), revision.clone())),
        )
        .on_close(close_menu)
        .build(k, layer)
}

/// The name field in a tab's place, focused by whoever opens it.
fn field(name: &TextEdit, edit: &Edit, k: &Kit) -> El {
    NameField {
        key: "folder-name-field".to_owned(),
        label: "Folder name",
        width: FOLDER_FIELD_WIDTH,
        edit: |s: &mut State| page(s).map(|page| &mut page.folders.name),
        save,
        cancel: |s: &mut State| {
            if let Some(page) = page(s) {
                page.folders.edit = None;
            }
        },
        returns_to: edit.returns_to(),
    }
    .build(name, k)
}

fn start_create(s: &mut State, tx: &mut Tx) {
    open_field(s, Edit::Create, String::new(), tx);
}

fn start_rename(s: &mut State, id: &FolderId, name: &str, tx: &mut Tx) {
    open_field(s, Edit::Rename(id.clone()), name.to_owned(), tx);
}

fn open_field(s: &mut State, edit: Edit, name: String, tx: &mut Tx) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    close_menu(s);
    if let Some(page) = page(s) {
        page.folders.edit = Some(edit);
        page.folders.name = TextEdit::new(name);
        tx.focus("folder-name-field", true);
        tx.scroll_into_view("folder-name-field");
    }
}

/// Enter in the name field: a new folder shows by its name until the library holds it, and a
/// rename ends the edit. A blank name cancels; while anything blocks, Enter saves nothing and
/// leaves the field open with its name. Once the field closes, focus goes back as Escape's does.
fn save(s: &mut State, tx: &mut Tx) {
    let Some(folders) = page(s).map(|page| &mut page.folders) else {
        return;
    };
    let Some(edit) = folders.edit.clone() else {
        return;
    };
    let name = folders.name.text.trim().to_owned();
    if name.is_empty() {
        folders.end_edit();
        tx.focus(edit.returns_to(), true);
        tx.scroll_into_view(edit.returns_to());
        return;
    }
    let change = match &edit {
        Edit::Create => OrganizationChange::CreateFolder { name: name.clone() },
        Edit::Rename(id) => OrganizationChange::RenameFolder {
            id: id.clone(),
            name: name.clone(),
        },
    };
    let client = s.svc.client.clone();
    let saving = async move { client.change_organization(change).await };
    let landed = |s: &mut State, _: &_| {
        if let Some(page) = page(s) {
            page.folders.creating = None;
        }
    };
    if short_work::run(s, saving, landed)
        && let Some(folders) = page(s).map(|page| &mut page.folders)
    {
        folders.edit = None;
        folders.creating = (edit == Edit::Create).then_some(name);
        tx.focus(edit.returns_to(), true);
        tx.scroll_into_view(edit.returns_to());
    }
}

#[cfg(test)]
mod tests;
