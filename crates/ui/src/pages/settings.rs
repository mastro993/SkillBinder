//! Settings (design `docs/design/settings/prototypes/header-tabs.html`, variant B "Search in
//! header"): the header holds a tab per section after All, and the search at its end. A section's
//! tab shows only that section; All shows every section under a small label. The search covers
//! every section: it disables the tabs of the sections it hides, and while the chosen tab has no
//! match the page shows All's results.

mod agents;
mod catalog;
pub(crate) mod command_line;
mod general;
mod library;
#[cfg(test)]
mod tests;
mod updates;

use crate::shell::{Page, page_key};
use crate::state::{Route, State, WindowState};
use agents::mcp;
use catalog::{Group, Section, caption, search};
use rune::{El, TextEdit, Tx, col, el, icon, row};
use rune_kit::{Kit, TextInput};
use skillbinder_design::card_list::card_list;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::header_tab::{TabState, header_tab, tab_divider};
use skillbinder_design::icons::SEARCH;
use skillbinder_design::section_header::section_header;
use skillbinder_design::settings::SEARCH_WIDTH;
use skillbinder_design::tokens::{icon as glyph, space};

/// Settings' part of the window. The tab and the search last until the window leaves the page;
/// an action keeps running, and keeps its row waiting, wherever the window goes.
#[derive(Default)]
pub(crate) struct SettingsPage {
    search: TextEdit,
    /// The chosen section, or All while none is.
    tab: Option<Section>,
    /// The Theme select is open.
    picks_theme: bool,
    command_line: command_line::CommandLine,
    mcp: mcp::Clients,
}

impl SettingsPage {
    pub(crate) fn leave(&mut self) {
        self.search = TextEdit::default();
        self.tab = None;
        self.picks_theme = false;
    }

    /// Whether an action that may install or remove the command runs, the command line tool
    /// row's or the MCP server group's: each keeps the other's controls inactive, so two never
    /// overlap.
    fn changing_command(&self) -> bool {
        self.command_line.changes() || self.mcp.changes()
    }
}

/// The page's part of the window, if one shows.
fn page(s: &mut State) -> Option<&mut SettingsPage> {
    s.window.as_mut().map(|window| &mut window.pages.settings)
}

fn shows(s: &State) -> bool {
    let window = s.window.as_ref();
    window.is_some_and(|window| window.nav.route() == &Route::Settings)
}

/// The window arrived at a page: Settings reads the command's state and the agents' connections.
pub(crate) fn opened(s: &mut State) {
    if shows(s) {
        command_line::read(s);
        mcp::read(s);
    }
}

/// The window regained the focus: an agent such as Cursor may have been connected outside
/// SkillBinder.
pub(crate) fn refocused(s: &mut State) {
    if shows(s) {
        mcp::read(s);
    }
}

/// Opens Settings on its Agents tab, for a link into Settings about agents.
pub(crate) fn show_agents(s: &mut State, tx: &mut Tx) {
    s.navigate(|nav| nav.go(Route::Settings));
    if shows(s) {
        choose(s, Some(Section::Agents), tx);
    }
}

/// The tab the page shows: the chosen section while the search finds something in it, else All.
fn shown_tab(chosen: Option<Section>, found: &[Section]) -> Option<Section> {
    chosen.filter(|chosen| found.contains(chosen))
}

pub(crate) fn view(s: &State, window: &WindowState, k: &Kit, layer: &mut Vec<El>) -> Page {
    let page = &window.pages.settings;
    let typed = page.search.text.trim();
    // Each section the search finds something in, with the groups it keeps.
    let found: Vec<(Section, Vec<Group>)> = Section::ALL
        .into_iter()
        .map(|section| (section, groups(section, s, page, k, layer)))
        .map(|(section, groups)| (section, search(section, groups, typed)))
        .filter(|(_, groups)| !groups.is_empty())
        .collect();
    let sections: Vec<Section> = found.iter().map(|(section, _)| *section).collect();
    let shown = shown_tab(page.tab, &sections);
    let elsewhere = page
        .tab
        .filter(|_| shown.is_none() && !found.is_empty())
        .map(|chosen| {
            let line = format!("No match in {} · showing all", chosen.title());
            caption("settings-elsewhere", line, k)
        });
    let none = found.is_empty().then(|| {
        EmptyState::icon("settings-none", &SEARCH, "No settings found")
            .description(format!("Nothing matches “{typed}”."))
            .build(k)
    });
    let blocks = found
        .into_iter()
        .filter(|(section, _)| shown.is_none_or(|shown| shown == *section))
        .map(|(section, groups)| block(section, groups, shown.is_none(), k));
    let body = col()
        .key("settings-page")
        .w_full()
        .gap(space::XXXL)
        .children(elsewhere)
        .children(blocks)
        .children(none);
    Page {
        title: Some(tabs(shown, &sections, k)),
        actions: vec![field(page, k)],
        toolbar: None,
        body,
    }
}

/// The groups of `section`, every row in place, before a search narrows them.
fn groups(
    section: Section,
    s: &State,
    page: &SettingsPage,
    k: &Kit,
    layer: &mut Vec<El>,
) -> Vec<Group> {
    match section {
        Section::General => general::groups(s, page, k, layer),
        Section::Agents => agents::groups(s, page, k),
        Section::Library => library::groups(s, k),
        Section::Updates => updates::groups(s, k),
        Section::Troubleshooting => general::troubleshooting(s, k),
    }
}

/// The header's tabs: All, a divider, then a tab per section, inactive while the search finds
/// nothing in it. Past the title slot's width they scroll sideways.
fn tabs(shown: Option<Section>, found: &[Section], k: &Kit) -> El {
    let tab = |key: &str, name, section: Option<Section>| {
        let hidden = section.is_some_and(|section| !found.contains(&section));
        let state = match (hidden, shown == section) {
            (true, _) => TabState::Inactive,
            (false, true) => TabState::Selected,
            (false, false) => TabState::Idle,
        };
        let choose = move |s: &mut State, tx: &mut Tx| choose(s, section, tx);
        header_tab(name, state, choose, k).key(format!("{key}-tab"))
    };
    let strip = row()
        .key("settings-tabs")
        .role("tablist")
        .label("Settings sections")
        .gap(space::XS)
        .items_center()
        .child(tab("settings-all", "All", None))
        .child(tab_divider(k))
        .children(Section::ALL.map(|section| tab(section.key(), section.title(), Some(section))));
    el().key("settings-strip")
        .scroll_x()
        .w_full()
        .min_w(0.0)
        .child(strip)
}

/// Chooses `tab`, All for none, which opens at its top.
fn choose(s: &mut State, tab: Option<Section>, tx: &mut Tx) {
    if let Some(page) = page(s) {
        page.tab = tab;
        tx.scroll_to_instant(page_key(&Route::Settings), 0.0, 0.0);
    }
}

/// The search at the header's end.
fn field(page: &SettingsPage, k: &Kit) -> El {
    TextInput::new(&page.search)
        .placeholder("Search settings")
        .label("Search settings")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(Some(SEARCH_WIDTH))
        .on_edit_opt(|s: &mut State| self::page(s).map(|page| &mut page.search))
        .build(k)
        .key("settings-search")
}

/// A section's groups, under its glyph and title, small and muted, when `labeled`.
fn block(section: Section, groups: Vec<Group>, labeled: bool, k: &Kit) -> El {
    let key = section.key();
    let label = labeled.then(|| {
        row()
            .gap(space::XS)
            .items_center()
            .child(
                icon(section.icon(), glyph::SM)
                    .color(k.c.text_muted)
                    .a11y_hidden(),
            )
            .child(section_header(
                format!("{key}-title"),
                section.title(),
                None,
                k,
            ))
    });
    // Keyed by title, which one group of a section may lack: a search drops groups and the MCP
    // server arrives late, and the others must keep their focus.
    let groups = groups.into_iter().map(|group| {
        let name = group.title.unwrap_or("rows");
        card(&format!("{key}-group-{name}"), group, k)
    });
    col()
        .key(key)
        .w_full()
        .gap(space::SM)
        .children(label)
        .child(
            col()
                .key(format!("{key}-groups"))
                .w_full()
                .gap(space::XL)
                .children(groups),
        )
}

/// A group keyed `key`: its title and description, then its rows in a card keyed `{key}-card`, or
/// what it shows with none.
fn card(key: &str, group: Group, k: &Kit) -> El {
    let Group {
        title,
        description,
        rows,
        empty,
    } = group;
    let title = title.map(|title| section_header(format!("{key}-title"), title, None, k));
    let description = description.map(|line| caption(format!("{key}-description"), line, k));
    let head = (title.is_some() || description.is_some()).then(|| {
        col()
            .w_full()
            .gap(space::XXS)
            .children(title)
            .children(description)
    });
    let empty = empty
        .filter(|_| rows.is_empty())
        .map(|empty| col().w_full().padding(space::LG).child(empty));
    let rows = rows.into_iter().map(|row| row.build(k)).chain(empty);
    col()
        .key(key)
        .w_full()
        .gap(space::SM)
        .children(head)
        .child(card_list(rows, k).key(format!("{key}-card")))
}
