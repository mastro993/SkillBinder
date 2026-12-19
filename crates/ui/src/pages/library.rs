//! Library (#321): the library's skills by name, narrowed by the search and by a folder tab,
//! whose menu deletes the folder. Its Plugins tab, filters, place popover, and grid return when
//! the page ports (ADR 0044).

pub(crate) mod copies;
pub(crate) mod dates;
pub(crate) mod review;
pub(crate) mod targets;
#[cfg(test)]
mod tests;

use crate::dialogs::{DeleteFolder, DialogState};
use crate::snapshot_query::{LibraryFilter, Places, Query, library_skills};
use crate::state::{Route, State};
use rune::{El, PointerPress, TextEdit, col, row, text};
use rune_kit::{ButtonVariant, Kit, ListRow, MenuItem, TextInput, context_menu};
use skillbinder_design::{library, page, tokens::text as style};
use skillbinder_proto::{FolderId, LibrarySnapshot};

/// What Library keeps while the window shows.
#[derive(Default)]
pub(crate) struct LibraryPage {
    pub(crate) search: TextEdit,
    /// The folder tab, or none for All skills.
    pub(crate) tab: Option<FolderId>,
    /// The folder tab whose menu is open, and where it opened.
    menu: Option<(FolderId, PointerPress)>,
}

/// Library's page, when the window shows.
fn page(s: &mut State) -> Option<&mut LibraryPage> {
    s.window.as_mut().map(|window| &mut window.pages.library)
}

/// Closes the folder menu and asks to delete folder `id`, as the library's `revision` has it.
pub(crate) fn ask_delete(s: &mut State, id: FolderId, revision: String) {
    if let Some(window) = &mut s.window {
        window.pages.library.menu = None;
        window.dialog = DialogState::DeleteFolder(DeleteFolder::new(id, revision));
    }
}

/// The key of a folder tab, or of All skills: the dialog returns focus to it.
pub(crate) fn tab_key(tab: Option<&FolderId>) -> String {
    tab.map_or_else(|| "folder-all".to_owned(), |id| format!("folder-{id}"))
}

pub(crate) fn view(s: &State, shown: &LibraryPage, k: &Kit, layer: &mut Vec<El>) -> El {
    let Some(library) = &s.snapshot.library else {
        return text("Loading the library…")
            .font(style::BODY_MD)
            .color(k.c.text_muted);
    };
    // A tab whose folder is gone shows All skills.
    let tab = shown.tab.as_ref().filter(|id| {
        library
            .library
            .folders
            .iter()
            .any(|folder| &folder.id == *id)
    });
    let search = shown.search.text.trim().to_lowercase();
    let places = Places::new(&s.snapshot);
    let query = Query {
        folder: tab,
        search: &search,
        filter: LibraryFilter::default(),
        keep: None,
    };
    let skills = library_skills(&s.snapshot, &places, &library.library.active_preset, query);
    let rows = skills.iter().map(|skill| {
        let id = skill.id.clone();
        let mut item = ListRow::new(skill.id.as_str())
            .key(format!("skill-{}", skill.id))
            .on_press(move |s: &mut State| s.navigate(|nav| nav.go(Route::Skill(id.clone()))));
        if let Some(details) = library.details.get(&skill.id) {
            item = item.description(details.description.as_str());
        }
        item.build(k)
    });
    let list = if skills.is_empty() {
        text(if search.is_empty() {
            "No skills here yet."
        } else {
            "No skills match the search."
        })
        .font(style::BODY_MD)
        .color(k.c.text_muted)
    } else {
        col().key("library-list").w_full().children(rows)
    };
    col()
        .key("library")
        .w_full()
        .gap(page::GAP)
        .child(tabs(library, tab, shown, k, layer))
        .child(
            TextInput::new(&shown.search)
                .placeholder("Search skills")
                .label("Search skills")
                .width(None)
                .on_edit_opt(|s: &mut State| page(s).map(|page| &mut page.search))
                .build(k)
                .key("library-search"),
        )
        .child(list)
}

/// All skills, then each folder: pressing one shows its skills, and a folder's secondary press
/// opens its menu.
fn tabs(
    library: &LibrarySnapshot,
    tab: Option<&FolderId>,
    shown: &LibraryPage,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let all = tab_button("All skills", None, tab.is_none(), k);
    let folders = library.library.folders.iter().map(|folder| {
        let id = folder.id.clone();
        let button = tab_button(&folder.name, Some(&folder.id), tab == Some(&folder.id), k)
            .on_secondary_press(move |s: &mut State, press, _| {
                if let Some(page) = page(s) {
                    page.menu = Some((id.clone(), press));
                }
            });
        let open = shown.menu.as_ref().filter(|(open, _)| open == &folder.id);
        let (id, revision) = (folder.id.clone(), library.revision.clone());
        context_menu(
            format!("folder-menu-{}", folder.id),
            button,
            open.map(|(_, at)| *at),
        )
        .item(
            MenuItem::new("Delete…")
                .danger(true)
                .key("folder-delete")
                .on_select(move |s: &mut State| ask_delete(s, id.clone(), revision.clone())),
        )
        .on_close(|s: &mut State| {
            if let Some(page) = page(s) {
                page.menu = None;
            }
        })
        .build(k, layer)
    });
    row()
        .key("folder-tabs")
        .role("tablist")
        .label("Folders")
        .h(library::TOOLBAR_HEIGHT)
        .gap(library::TILE_GAP)
        .items_center()
        .child(all)
        .children(folders)
}

fn tab_button(name: &str, id: Option<&FolderId>, selected: bool, k: &Kit) -> El {
    let tab = id.cloned();
    let variant = if selected {
        ButtonVariant::Neutral
    } else {
        ButtonVariant::Ghost
    };
    rune_kit::Button::new(name)
        .variant(variant)
        .on_press(move |s: &mut State| {
            if let Some(page) = page(s) {
                page.tab = tab.clone();
            }
        })
        .build(k)
        .key(tab_key(id))
        .role("tab")
        .a11y_selected(selected)
}
