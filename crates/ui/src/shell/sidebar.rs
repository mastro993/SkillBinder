//! The sidebar: a band that moves the window, with the sidebar's toggle, Back, and Forward; then
//! Explore and Library; the Presets, Workspaces, and Agents sections, which scroll together and
//! fold from their titles; then Sync, and Settings beside the button that switches light and
//! dark. It sits in Kit's split view, whose grip resizes it. Its width, whether it shows, and the
//! folded sections are saved preferences.

mod agents;
mod chrome;
mod looks;
mod menu;
mod preset_menu;
mod presets;
mod rows;
#[cfg(test)]
mod tests;
mod workspace_menu;
mod workspaces;

pub(crate) use chrome::{go_back, go_forward, page_controls, toggle};
pub(crate) use rows::count;

use crate::snapshot_query::library_total;
use crate::state::{Route, State};
use crate::{appearance, preferences};
use rune::{Cx, El, TextEdit, Tx, col, row};
use rune_kit::shell::RowStatus;
use rune_kit::{
    ColorPicker, Hsv, Kit, PaneState, Sidebar as KitSidebar, SidebarRow, SidebarSection,
};
use skillbinder_design::icons::{COMPASS, GIT_BRANCH, LIBRARIES, SETTINGS};
use skillbinder_design::sidebar::{MAX_WIDTH, MIN_WIDTH, ROW_GAP};
use skillbinder_proto::{
    AppSnapshot, Preferences, PresetColor, PresetId, SidebarSection as Section, SyncSnapshot,
    SyncState, WorkspaceId,
};
use std::collections::BTreeSet;

/// The sidebar's width, whether it shows, and its folded sections: kept from launch to quit, as
/// the preferences save them.
pub(crate) struct Layout {
    pub(crate) pane: PaneState,
    folded: BTreeSet<Section>,
    /// The Custom color picker's color and hex code, while a Color menu shows it.
    custom: Custom,
}

#[derive(Default)]
struct Custom {
    picked: Hsv,
    hex: TextEdit,
    /// Whether a committed custom color is saving.
    saving: bool,
    /// The newest color committed while one was saving, and its row: it saves once that lands.
    waiting: Option<(menu::MenuRow, Option<PresetColor>)>,
}

impl Custom {
    /// Starts the picker at `color`.
    fn start(&mut self, color: Hsv) {
        self.picked = color;
        ColorPicker::sync_hex(&mut self.hex, color);
    }
}

impl Layout {
    /// The sidebar as `preferences` left it.
    pub(crate) fn new(preferences: &Preferences) -> Self {
        let default = Preferences::default().sidebar_width;
        let pane = PaneState::new(default)
            .range(MIN_WIDTH, MAX_WIDTH)
            .with_width(preferences.sidebar_width)
            .auto_collapse(false);
        Self {
            pane: match preferences.sidebar_collapsed {
                true => pane.collapsed(),
                false => pane,
            },
            folded: preferences.folded_sections.clone(),
            custom: Custom::default(),
        }
    }

    fn folded(&self, section: Section) -> bool {
        self.folded.contains(&section)
    }
}

/// What the window's sidebar edits: the presets' and workspaces' name fields and drags, and the
/// open row menu.
#[derive(Default)]
pub(crate) struct Edits {
    presets: rows::Rows<PresetId>,
    workspaces: rows::Rows<WorkspaceId>,
    menu: Option<menu::RowMenu>,
    /// The preset a click switches to, which shows active while the switch runs.
    switching: Option<PresetId>,
}

impl Edits {
    pub(crate) fn close_menu(&mut self) {
        self.menu = None;
    }
}

pub(super) fn view(s: &State, route: &Route, k: &Kit, cx: &Cx<State>, layer: &mut Vec<El>) -> El {
    let Some(window) = &s.window else {
        return col();
    };
    let snapshot = &s.snapshot;
    let explore = nav_row("Explore", &COMPASS, Route::Explore, route, k).key("nav-explore");
    // Library's count includes the plugin skills it lists (A17).
    let skills = library_total(snapshot);
    let library = SidebarRow::new("Library")
        .icon(&LIBRARIES)
        .detail(rows::count(skills))
        .selected(selected(route, &Route::Library))
        .on_select(go(Route::Library))
        .build(k)
        .key("nav-library");
    let sync = nav_row_with(
        "Sync",
        &GIT_BRANCH,
        Route::Sync,
        route,
        k,
        sync_status(snapshot),
    );
    let settings = nav_row("Settings", &SETTINGS, Route::Settings, route, k)
        .key("nav-settings")
        .grow(1.0)
        .min_w(0.0);
    let settings = row()
        .key("sidebar-settings")
        .w_full()
        .gap(ROW_GAP)
        .items_center()
        .child(settings)
        .child(appearance::toggle(cx.system_dark(), k));
    let mut sidebar = KitSidebar::new()
        .label("Pages")
        .header(explore)
        .header(library);
    if let Some(library) = &snapshot.library {
        sidebar = sidebar.section(presets::section(s, library, &window.sidebar, k, cx, layer));
    }
    sidebar = sidebar.section(workspaces::section(s, &window.sidebar, route, k, cx, layer));
    if let Some(agents) = agents::section(s, route, k) {
        sidebar = sidebar.section(agents);
    }
    let sidebar = sidebar
        .footer(sync.key("nav-sync"))
        .footer(settings)
        .build(k);
    col()
        .key("sidebar-column")
        .w_full()
        .h_full()
        .child(chrome::band(s, window, k, cx))
        .child(sidebar.grow(1.0).min_h(0.0))
}

/// Saves the sidebar's width once the grip resizes it.
pub(super) fn resized(s: &mut State, width: f32) {
    let shown = s.sidebar.pane.is_open();
    preferences::save(
        s,
        |preferences| {
            preferences.sidebar_width = width;
            preferences.sidebar_collapsed = !shown;
        },
        |_| {},
    );
}

/// A section whose title folds its rows, while it has any.
fn section(s: &State, title: &str, section: Section, empty: bool) -> SidebarSection {
    let folded = s.sidebar.folded(section);
    let shown = SidebarSection::new(title).key(format!("section-{title}"));
    match empty {
        true => shown,
        false => shown
            .collapsed(folded)
            .on_toggle(move |s: &mut State, tx: &mut Tx| fold(s, section, tx)),
    }
}

/// Folds `section`, or unfolds it, and saves which sections are folded.
fn fold(s: &mut State, section: Section, tx: &mut Tx) {
    let folded = &mut s.sidebar.folded;
    if !folded.remove(&section) {
        folded.insert(section);
    }
    let folded = folded.clone();
    tx.animated();
    preferences::save(
        s,
        |preferences| preferences.folded_sections = folded,
        |_| {},
    );
}

/// Unfolds `section` before it gains a new or edited row.
fn unfold(s: &mut State, section: Section, tx: &mut Tx) {
    if s.sidebar.folded(section) {
        fold(s, section, tx);
    }
}

fn nav_row(name: &str, icon: &'static rune::Icon, target: Route, route: &Route, k: &Kit) -> El {
    nav_row_with(name, icon, target, route, k, None)
}

fn nav_row_with(
    name: &str,
    icon: &'static rune::Icon,
    target: Route,
    route: &Route,
    k: &Kit,
    status: Option<RowStatus>,
) -> El {
    let row = SidebarRow::new(name)
        .icon(icon)
        .selected(selected(route, &target))
        .on_select(go(target));
    match status {
        Some(status) => row.status(status),
        None => row,
    }
    .build(k)
}

/// Whether the row opening `row` is selected on `route`: Library is selected on a skill's page
/// and a plugin's pages too. Presets are activated in place and never select a page.
fn selected(route: &Route, row: &Route) -> bool {
    let under_library = matches!(
        route,
        Route::Skill(_) | Route::Plugin(_) | Route::PluginSkill(..)
    );
    route == row || (under_library && row == &Route::Library)
}

/// Sync's mark: a spinner while it syncs, and a dot while changes wait for it.
fn sync_status(snapshot: &AppSnapshot) -> Option<RowStatus> {
    match snapshot.syncing {
        Some(_) => Some(RowStatus::Busy),
        None => needs_sync(&snapshot.sync).then_some(RowStatus::Unread),
    }
}

/// Local or remote changes are waiting for Push, Pull, or Sync, or choices before a Sync.
fn needs_sync(sync: &SyncSnapshot) -> bool {
    matches!(
        sync.state,
        SyncState::NeedsPull
            | SyncState::NeedsPush
            | SyncState::NeedsSync
            | SyncState::NeedsResolve
    ) || sync.changed_files > 0
}

fn go(target: Route) -> impl Fn(&mut State, &mut Tx) + 'static {
    move |s, _| s.navigate(|nav| nav.go(target.clone()))
}
