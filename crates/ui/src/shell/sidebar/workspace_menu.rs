//! A workspace's menu: Rename, Color, and Icon, whose grid leads with the folder and ends with
//! choosing an image; Remove Image while it has one; Move Up and Move Down; then Remove…, which
//! asks first. An image is picked in the system's file picker and copied into the app's storage.

use super::looks;
use super::menu::{self, Look, MenuRow};
use super::workspaces::{self, ordered};
use crate::dialogs::remove_workspace;
use crate::presets::{preset_ink, workspace_glyph};
use crate::short_work;
use crate::state::State;
use rune::{El, FileDialogOptions, FileDialogResult, PointerPress, Tx};
use rune_kit::{Hsv, Kit, MenuEntry, MenuItem, context_menu};
use skillbinder_design::icons::{ARROW_DOWN, ARROW_UP, DELETE, IMAGE, PENCIL_EDIT};
use skillbinder_proto::{AppError, PresetIcon, Workspace, WorkspaceId};

/// `row` inside the menu of `workspace`, the one at `index` of `len`.
pub(super) fn wrap(
    s: &State,
    workspace: &Workspace,
    index: usize,
    len: usize,
    row: El,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let menu_row = MenuRow::Workspace(workspace.id.clone());
    let start = Hsv::from_color(preset_ink(workspace.color, k));
    let opened = menu_row.clone();
    let row = row.on_secondary_press(move |s: &mut State, press: PointerPress, _: &mut Tx| {
        menu::open(s, opened.clone(), press, start);
    });
    let at = menu::opened_at(s, &menu_row);
    let key = format!("workspace-menu-{}", workspace.id);
    let shown = context_menu(key, row, at).on_close(menu::close);
    if at.is_none() {
        return shown.build(k, layer);
    }
    let blocked = s.gate.blocked(&s.snapshot);
    let sub = menu::shown_sub(s);
    let (id, name) = (workspace.id.clone(), workspace.name.clone());
    let rename = MenuItem::new("Rename")
        .key("workspace-rename")
        .icon(&PENCIL_EDIT)
        .aria_disabled(blocked)
        .on_select_tx(move |s: &mut State, tx: &mut Tx| {
            workspaces::start_rename(s, &id, &name, tx);
        });
    let id = workspace.id.clone();
    let choose = match workspace.image {
        Some(_) => "Change Image…",
        None => "Choose Image…",
    };
    let more = vec![
        MenuEntry::Separator,
        MenuEntry::item(
            MenuItem::new(choose)
                .key("workspace-image-choose")
                .icon(&IMAGE)
                .aria_disabled(blocked)
                .on_select_tx(move |s: &mut State, tx: &mut Tx| choose_image(s, id.clone(), tx)),
        ),
    ];
    let choices: Vec<Option<PresetIcon>> = std::iter::once(None)
        .chain(PresetIcon::ALL.map(Some))
        .collect();
    let lead = workspace_glyph(workspace.icon);
    let icon = looks::icon_item(lead, &choices, workspace.icon, more, sub, k);
    let mut shown = shown
        .item(rename)
        .item(looks::color(s, workspace.color, sub, k))
        .item(icon);
    if workspace.image.is_some() {
        let icon = workspace.icon;
        shown = shown.item(
            MenuItem::new("Remove Image")
                .key("workspace-image-remove")
                .icon(&DELETE)
                .aria_disabled(blocked)
                .on_select_tx(move |s: &mut State, tx: &mut Tx| {
                    menu::pick(s, Look::Icon(icon), tx);
                }),
        );
    }
    let (up, down, id) = (
        workspace.id.clone(),
        workspace.id.clone(),
        workspace.id.clone(),
    );
    shown
        .separator()
        .item(
            MenuItem::new("Move Up")
                .key("workspace-move-up")
                .icon(&ARROW_UP)
                .aria_disabled(blocked || index == 0)
                .on_select(move |s: &mut State| step(s, &up, false)),
        )
        .item(
            MenuItem::new("Move Down")
                .key("workspace-move-down")
                .icon(&ARROW_DOWN)
                .aria_disabled(blocked || index + 1 >= len)
                .on_select(move |s: &mut State| step(s, &down, true)),
        )
        .separator()
        .item(
            MenuItem::new("Remove…")
                .key("workspace-remove")
                .icon(&DELETE)
                .danger(true)
                .aria_disabled(blocked)
                .on_select(move |s: &mut State| remove_workspace::ask(s, id.clone())),
        )
        .build(k, layer)
}

/// Moves workspace `id` one place up, or `down`.
fn step(s: &mut State, id: &WorkspaceId, down: bool) {
    menu::close(s);
    let mut order: Vec<WorkspaceId> = ordered(s).iter().map(|w| w.id.clone()).collect();
    let Some(at) = order.iter().position(|item| item == id) else {
        return;
    };
    let to = match down {
        true => at + 1,
        false => at.wrapping_sub(1),
    };
    if to < order.len() {
        order.swap(at, to);
        workspaces::save_order(s, order);
    }
}

/// Choose Image…: the system's file picker, unless anything blocks.
fn choose_image(s: &mut State, id: WorkspaceId, tx: &mut Tx) {
    menu::close(s);
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let options = FileDialogOptions {
        title: "Choose workspace icon".to_owned(),
        ..FileDialogOptions::default()
    };
    tx.open_file(
        options,
        move |s: &mut State, answer: FileDialogResult, _: &mut Tx| {
            let image = match answer {
                Ok(Some(image)) => image,
                Ok(None) => return,
                Err(_) => {
                    if let Some(window) = &mut s.window {
                        window.error = Some(AppError::storage());
                    }
                    return;
                }
            };
            let client = s.svc.client.clone();
            let saving = async move { client.set_workspace_image(id, image).await };
            short_work::run(s, saving, |_, _| {});
        },
    );
}
