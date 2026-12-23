//! The Workspaces section: the workspaces in their order, each with its image or glyph in its
//! color and the number of library skills it holds. A click opens its page; a workspace whose
//! folder is gone shows the warning mark. "+" picks a folder in the system's folder picker and
//! adds its projects as workspaces; it waits while anything blocks. Rename in a workspace's menu
//! names it in place, and a drag moves it.

use super::rows::{self, Edit, Rows};
use super::{Edits, go, unfold, workspace_menu};
use crate::name_field::NameField;
use crate::presets::{preset_ink, workspace_glyph};
use crate::reorder::Span;
use crate::short_work;
use crate::snapshot_query::workspace_skills;
use crate::state::{Route, State};
use rune::{Cx, Drag, El, FileDialogOptions, FileDialogResult, Tx};
use rune_kit::shell::RowStatus;
use rune_kit::{IconButton, IconButtonVariant, Kit, SidebarRow, SidebarSection};
use skillbinder_client::Client;
use skillbinder_design::icons::{ALERT_CIRCLE, PLUS};
use skillbinder_design::sidebar::FIELD_INSET;
use skillbinder_design::status_glyph::{Status, status_glyph};
use skillbinder_proto::{
    AppError, AppResult, ErrorCategory, SidebarSection as Section, Workspace, WorkspaceId,
};
use std::future::Future;
use std::path::PathBuf;

pub(super) const FIELD: &str = "workspace-name-field";
const ADD: &str = "workspace-add";

pub(super) fn key(id: &WorkspaceId) -> String {
    format!("nav-workspace-{id}")
}

pub(super) fn rows(s: &mut State) -> Option<&mut Rows<WorkspaceId>> {
    s.window
        .as_mut()
        .map(|window| &mut window.sidebar.workspaces)
}

/// The workspaces in their order.
pub(super) fn ordered(s: &State) -> Vec<&Workspace> {
    let mut stored: Vec<&Workspace> = s.snapshot.workspaces.iter().collect();
    stored.sort_by_key(|workspace| workspace.position);
    stored
}

pub(super) fn section(
    s: &State,
    edits: &Edits,
    route: &Route,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> SidebarSection {
    let shown = &edits.workspaces;
    let stored = ordered(s);
    let ids: Vec<WorkspaceId> = stored
        .iter()
        .map(|workspace| workspace.id.clone())
        .collect();
    let spans = rows::spans(&ids, key, cx);
    let field_width = s.sidebar.pane.width() - FIELD_INSET;
    let order = shown.order.order(&ids);
    let drawn = order.iter().enumerate().filter_map(|(at, id)| {
        let workspace = stored.iter().find(|workspace| &workspace.id == id)?;
        let renaming = Edit::Rename(id.clone());
        if shown.edit.as_ref() == Some(&renaming) {
            return Some(field(shown, workspace, field_width, k));
        }
        let slot = cx.layout(&key(id)).map_or(0.0, |rect| rect[1]);
        let row = workspace_row(s, workspace, route, spans.clone(), k)
            .offset(0.0, shown.order.offset(id, slot));
        Some(workspace_menu::wrap(
            s,
            workspace,
            at,
            stored.len(),
            row,
            k,
            layer,
        ))
    });
    let drawn: Vec<El> = drawn.collect();
    let add = IconButton::new(&PLUS)
        .variant(IconButtonVariant::GhostMuted)
        .label("Add workspace")
        .help("Add workspace")
        .aria_disabled(s.gate.blocked(&s.snapshot))
        .on_press(add_workspace)
        .build(k)
        .key(ADD);
    super::section(s, "Workspaces", Section::Workspaces, drawn.is_empty())
        .action(add)
        .rows(drawn)
}

/// The workspace's image on its color, once it is ready, or its glyph in its color.
pub(super) fn row_icon(s: &State, workspace: &Workspace, selected: bool, k: &Kit) -> El {
    let tile = workspace.color.map(|color| preset_ink(Some(color), k));
    let image = workspace
        .image
        .as_deref()
        .and_then(|path| s.images.icon(path, tile));
    image.unwrap_or_else(|| {
        let ink = match (workspace.color, selected) {
            (Some(color), _) => preset_ink(Some(color), k),
            (None, true) => k.c.icon_base,
            (None, false) => k.c.icon_muted,
        };
        rows::row_glyph(workspace_glyph(workspace.icon), ink)
    })
}

/// A workspace's row, which opens its page; a drag among `spans` moves it.
fn workspace_row(
    s: &State,
    workspace: &Workspace,
    route: &Route,
    spans: Option<Vec<(WorkspaceId, Span)>>,
    k: &Kit,
) -> El {
    let target = Route::Workspace(workspace.id.clone());
    let selected = route == &target;
    let count = workspace_skills(&s.snapshot, workspace).len();
    let name = s.window.as_ref().map_or(workspace.name.as_str(), |w| {
        w.sidebar.workspaces.name(&workspace.id, &workspace.name)
    });
    let mut row = SidebarRow::new(name)
        .avatar(row_icon(s, workspace, selected, k))
        .selected(selected)
        .on_select(go(target));
    let missing = "The workspace folder is missing.";
    if !workspace.missing {
        row = row.detail(rows::count(count));
    } else {
        let mark = status_glyph(
            format!("workspace-missing-{}", workspace.id),
            Status::Warning,
            &ALERT_CIRCLE,
            missing,
            k,
        );
        row = row.status(RowStatus::Other(mark));
    }
    let built = row.build(k).key(key(&workspace.id));
    let built = match workspace.missing {
        true => built.label(format!("{name}, folder missing")),
        false => built,
    };
    let id = workspace.id.clone();
    built.on_drag(move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
        if let Some(order) = rows::drag(s, rows, &id, drag, spans.as_deref()) {
            save_order(s, order);
        }
    })
}

/// Saves the workspaces' order.
pub(super) fn save_order(s: &mut State, order: Vec<WorkspaceId>) {
    let client = s.svc.client.clone();
    let saving = async move { client.reorder_workspaces(order).await };
    if !short_work::run(s, saving, |s, _| rows::settle(s, rows)) {
        rows::settle(s, rows);
    }
}

fn field(shown: &Rows<WorkspaceId>, workspace: &Workspace, width: f32, k: &Kit) -> El {
    let ink = workspace
        .color
        .map_or(k.c.icon_muted, |color| preset_ink(Some(color), k));
    let field = NameField {
        key: FIELD.to_owned(),
        label: "Workspace name",
        width,
        edit: |s: &mut State| rows(s).map(|rows| &mut rows.name),
        save,
        cancel: |s: &mut State| {
            if let Some(rows) = rows(s) {
                rows.edit = None;
            }
        },
        returns_to: key(&workspace.id),
    };
    let glyph = rows::row_glyph(workspace_glyph(workspace.icon), ink);
    rows::field_row(FIELD, glyph, field.build(&shown.name, k))
}

pub(super) fn start_rename(s: &mut State, id: &WorkspaceId, name: &str, tx: &mut Tx) {
    unfold(s, Section::Workspaces, tx);
    rows::open(
        s,
        rows,
        FIELD,
        Edit::Rename(id.clone()),
        name.to_owned(),
        tx,
    );
}

/// Enter in the name field saves the new name, which shows while it saves, and ends the edit; a
/// refused rename shows the stored name again. A blank name cancels; while
/// anything blocks, Enter saves nothing and leaves the field open.
fn save(s: &mut State, tx: &mut Tx) {
    let Some(rows_now) = rows(s) else {
        return;
    };
    let Some(Edit::Rename(id)) = rows_now.edit.clone() else {
        return;
    };
    let name = rows_now.name.text.trim().to_owned();
    if name.is_empty() {
        rows_now.edit = None;
        tx.focus(key(&id), true);
        return;
    }
    let client = s.svc.client.clone();
    let (renamed, shown) = (id.clone(), name.clone());
    let saving = async move { client.rename_workspace(renamed, name).await };
    let landed = |s: &mut State, _: &_| {
        if let Some(rows) = rows(s) {
            rows.renamed = None;
        }
    };
    if short_work::run(s, saving, landed)
        && let Some(rows) = rows(s)
    {
        rows.edit = None;
        rows.renamed = Some((id.clone(), shown));
        tx.focus(key(&id), true);
    }
}

/// "+": the system's folder picker, unless anything blocks.
fn add_workspace(s: &mut State, tx: &mut Tx) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    unfold(s, Section::Workspaces, tx);
    let options = FileDialogOptions {
        title: "Add workspace".to_owned(),
        ..FileDialogOptions::default()
    };
    tx.open_folder(options, picked);
}

/// The folder picker answered: a picked folder is granted, and its projects become workspaces,
/// which a scan then covers.
fn picked(s: &mut State, answer: FileDialogResult, _: &mut Tx) {
    run_picked(
        s,
        answer,
        "Couldn't add the workspace while other work runs.",
        |client, folder| async move {
            let grant = client.grant_directory(folder).await?;
            client.add_workspaces(grant.id).await
        },
    );
}

/// Runs `work` on what a system picker answered. A cancelled pick does nothing, and a picker
/// that failed shows the storage notice. Work that the gate refuses because something started
/// while the picker was open shows `refused` in the error notice, so the pick is never dropped
/// silently.
pub(super) fn run_picked<T, F>(
    s: &mut State,
    answer: FileDialogResult,
    refused: &str,
    work: impl FnOnce(Client, PathBuf) -> F,
) where
    T: Send + 'static,
    F: Future<Output = AppResult<T>> + Send + 'static,
{
    let path = match answer {
        Ok(Some(path)) => path,
        Ok(None) => return,
        Err(_) => return show(s, AppError::storage()),
    };
    let client = s.svc.client.clone();
    if !short_work::run(s, work(client, path), |_, _| {}) {
        let busy = AppError::new(ErrorCategory::Busy, refused, "Try again when it finishes.");
        show(s, busy);
    }
}

fn show(s: &mut State, error: AppError) {
    if let Some(window) = &mut s.window {
        window.error = Some(error);
    }
}
