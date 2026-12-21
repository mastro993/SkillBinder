//! Remove workspace: asks before SkillBinder forgets a workspace, which leaves the files in its
//! folder alone. The removal runs in the dialog, which closes once it is done; a scan then
//! stops listing the workspace's skills.

use super::{DialogState, close};
use crate::state::State;
use rune::machine::Attempt;
use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{AppResult, WorkspaceId};

pub(crate) struct RemoveWorkspace {
    id: WorkspaceId,
    pending: Option<Attempt>,
    error: Option<String>,
}

impl RemoveWorkspace {
    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
}

/// Remove…: asks before workspace `id` goes.
pub(crate) fn ask(s: &mut State, id: WorkspaceId) {
    if let Some(window) = &mut s.window {
        window.sidebar.close_menu();
        window.dialog = DialogState::RemoveWorkspace(RemoveWorkspace {
            id,
            pending: None,
            error: None,
        });
    }
}

pub(super) fn view(s: &State, dialog: &RemoveWorkspace, k: &Kit, layer: &mut Vec<El>) {
    let workspaces = &s.snapshot.workspaces;
    let name = workspaces
        .iter()
        .find(|workspace| workspace.id == dialog.id)
        .map_or("this workspace", |workspace| workspace.name.as_str());
    let pending = dialog.pending.is_some();
    let footer = row()
        .w_full()
        .padding(space::XL)
        .gap(space::MD)
        .justify_end()
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Ghost)
                .disabled(pending)
                .on_press(close)
                .build(k)
                .key("workspace-remove-cancel"),
        )
        .child(
            Button::new("Remove workspace")
                .variant(ButtonVariant::Danger)
                .disabled(pending || s.gate.blocked(&s.snapshot))
                .on_press(confirm)
                .build(k)
                .key("workspace-remove-confirm"),
        );
    let note = "Removes the workspace from SkillBinder. Files in the folder are not touched.";
    let mut body = col()
        .gap(space::MD)
        .padding(space::XL)
        .child(text(format!("Remove {name}?")).font(style::BODY_MD))
        .child(text(note).font(style::BODY_SM).color(k.c.text_muted));
    if let Some(error) = &dialog.error {
        body = body.child(
            text(error.as_str())
                .font(style::BODY_SM)
                .color(k.c.danger.fg),
        );
    }
    Dialog::new("remove-workspace", "Remove workspace")
        .open(true)
        .fit()
        .close_disabled(pending)
        .on_close(close)
        .focus_return(format!("nav-workspace-{}", dialog.id))
        .child(body)
        .footer(footer)
        .build(k, layer);
}

fn confirm(s: &mut State) {
    let blocked = s.gate.blocked(&s.snapshot);
    let Some(DialogState::RemoveWorkspace(dialog)) = s.window.as_mut().map(|w| &mut w.dialog)
    else {
        return;
    };
    if blocked || dialog.pending.is_some() {
        return;
    }
    let attempt = s.attempts.next();
    dialog.pending = Some(attempt);
    dialog.error = None;
    let id = dialog.id.clone();
    s.gate.attempt = Some(attempt);
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let result = client.remove_workspace(id).await;
        app.update(move |s, _| landed(s, attempt, result));
    });
}

fn landed(s: &mut State, attempt: Attempt, result: AppResult<()>) {
    if s.gate.attempt == Some(attempt) {
        s.gate.attempt = None;
    }
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::RemoveWorkspace(dialog) = &mut window.dialog else {
        return;
    };
    if dialog.pending != Some(attempt) {
        return;
    }
    match result {
        Ok(()) => window.dialog = DialogState::None,
        Err(error) => {
            dialog.pending = None;
            dialog.error = Some(error.message);
        }
    }
}
