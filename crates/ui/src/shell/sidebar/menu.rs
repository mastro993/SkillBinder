//! A preset's or workspace's menu, which a secondary click on its row opens at the pointer: which
//! row it is for, where it opened, and which of its submenus shows. A look picked in it saves
//! through the window's short work.

use crate::short_work;
use crate::state::State;
use rune::{PointerPress, Tx};
use rune_kit::Hsv;
use skillbinder_proto::{OrganizationChange, PresetColor, PresetIcon, PresetId, WorkspaceId};

/// The row a menu is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MenuRow {
    Preset(PresetId),
    Workspace(WorkspaceId),
}

/// The open row menu.
pub(super) struct RowMenu {
    pub(super) row: MenuRow,
    pub(super) at: PointerPress,
    pub(super) sub: Option<Sub>,
}

/// The submenu showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sub {
    Color,
    /// Color's Custom picker, beside Color's list.
    Custom,
    Icon,
}

/// A look a menu picks for its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    Color(Option<PresetColor>),
    /// A workspace's glyph, `None` for the folder; a preset always has one.
    Icon(Option<PresetIcon>),
}

/// Where the row's menu opened, while it shows.
pub(super) fn opened_at(s: &State, row: &MenuRow) -> Option<PointerPress> {
    let menu = s.window.as_ref()?.sidebar.menu.as_ref()?;
    (&menu.row == row).then_some(menu.at)
}

/// The submenu of the row's menu that shows.
pub(super) fn shown_sub(s: &State) -> Option<Sub> {
    s.window.as_ref()?.sidebar.menu.as_ref()?.sub
}

/// Opens `row`'s menu where the pointer `press`ed, starting the Custom picker at `color`.
pub(super) fn open(s: &mut State, row: MenuRow, press: PointerPress, color: Hsv) {
    s.sidebar.custom.start(color);
    if let Some(window) = &mut s.window {
        window.sidebar.menu = Some(RowMenu {
            row,
            at: press,
            sub: None,
        });
    }
}

pub(super) fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.sidebar.menu = None;
    }
}

/// Shows `sub`, or with `open` unset, the submenu it sits in.
pub(super) fn show_sub(s: &mut State, sub: Sub, open: bool) {
    let shown = match (sub, open) {
        (sub, true) => Some(sub),
        (Sub::Custom, false) => Some(Sub::Color),
        (Sub::Color | Sub::Icon, false) => None,
    };
    if let Some(menu) = s.window.as_mut().and_then(|w| w.sidebar.menu.as_mut()) {
        menu.sub = shown;
    }
}

/// Saves `look` for `row`, unless anything blocks it, and returns whether the save started.
/// `landed` runs once it lands, whatever the outcome.
pub(super) fn apply(s: &mut State, row: &MenuRow, look: Look, landed: fn(&mut State)) -> bool {
    let client = s.svc.client.clone();
    match (row.clone(), look) {
        (MenuRow::Preset(id), Look::Color(color)) => {
            let change = OrganizationChange::SetPresetColor { id, color };
            short_work::run(
                s,
                async move { client.change_organization(change).await },
                move |s, _| landed(s),
            )
        }
        (MenuRow::Preset(id), Look::Icon(icon)) => {
            let icon = icon.unwrap_or_default();
            let change = OrganizationChange::SetPresetIcon { id, icon };
            short_work::run(
                s,
                async move { client.change_organization(change).await },
                move |s, _| landed(s),
            )
        }
        (MenuRow::Workspace(id), Look::Color(color)) => short_work::run(
            s,
            async move { client.set_workspace_color(id, color).await },
            move |s, _| landed(s),
        ),
        (MenuRow::Workspace(id), Look::Icon(icon)) => short_work::run(
            s,
            async move { client.set_workspace_icon(id, icon).await },
            move |s, _| landed(s),
        ),
    }
}

/// Saves `look` for the row of the menu that shows, and closes the menu.
pub(super) fn pick(s: &mut State, look: Look, _: &mut Tx) {
    let Some(row) = s
        .window
        .as_ref()
        .and_then(|w| w.sidebar.menu.as_ref())
        .map(|m| m.row.clone())
    else {
        return;
    };
    close(s);
    apply(s, &row, look, |_| {});
}
