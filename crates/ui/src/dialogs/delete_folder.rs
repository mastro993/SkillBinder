//! Delete folder: confirms deleting a library folder, whose skills stay in the library, unfiled.
//! The delete is the window's short work (spec rule 12): while it runs the dialog stays open, and
//! its landing closes the dialog only if it is still the dialog the delete started in.

use super::{DialogState, close};
use crate::pages::library::tab_key;
use crate::state::State;
use rune::machine::Attempt;
use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{AppResult, FolderId, OrganizationChange};

/// The folder to delete, as the confirmation showed it.
pub(crate) struct DeleteFolder {
    id: FolderId,
    /// The library revision the confirmation was shown for: the engine refuses a delete the
    /// library moved on from.
    revision: String,
    /// The delete that runs now.
    pending: Option<Attempt>,
    /// Why the last delete failed.
    error: Option<String>,
}

impl DeleteFolder {
    pub(crate) fn new(id: FolderId, revision: String) -> Self {
        Self {
            id,
            revision,
            pending: None,
            error: None,
        }
    }
}

pub(super) fn view(s: &State, dialog: &DeleteFolder, k: &Kit, layer: &mut Vec<El>) {
    let library = s.snapshot.library.as_ref();
    let name = library
        .and_then(|library| {
            let folders = &library.library.folders;
            folders.iter().find(|folder| folder.id == dialog.id)
        })
        .map_or("this folder", |folder| folder.name.as_str());
    let skills = library.map_or(0, |library| {
        let skills = &library.library.skills;
        let filed =
            |skill: &&skillbinder_proto::Skill| skill.folder_id.as_ref() == Some(&dialog.id);
        skills.iter().filter(filed).count()
    });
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
                .key("folder-delete-cancel"),
        )
        .child(
            Button::new("Delete folder")
                .variant(ButtonVariant::Danger)
                .disabled(pending || s.gate.blocked(&s.snapshot))
                .on_press(confirm)
                .build(k)
                .key("folder-delete-confirm"),
        );
    let mut body = col().gap(space::MD).padding(space::XL).child(
        text(format!(
            "Delete {name}? Its {skills} skills stay in the library."
        ))
        .font(style::BODY_MD),
    );
    if let Some(error) = &dialog.error {
        body = body.child(
            text(error.as_str())
                .font(style::BODY_SM)
                .color(k.c.danger.fg),
        );
    }
    // While the delete runs only its landing closes the dialog: success removes the folder's tab,
    // so focus goes to All skills; a failure keeps the dialog, and Cancel returns to the tab.
    let trigger = tab_key((!pending).then_some(&dialog.id));
    Dialog::new("delete-folder", "Delete folder")
        .open(true)
        .fit()
        .close_disabled(pending)
        .on_close(close)
        .focus_return(trigger)
        .child(body)
        .footer(footer)
        .build(k, layer);
}

/// Starts the delete, unless one runs or the gate refuses a change.
fn confirm(s: &mut State) {
    let blocked = s.gate.blocked(&s.snapshot);
    let Some(DialogState::DeleteFolder(dialog)) =
        s.window.as_mut().map(|window| &mut window.dialog)
    else {
        return;
    };
    if blocked || dialog.pending.is_some() {
        return;
    }
    let attempt = s.attempts.next();
    dialog.pending = Some(attempt);
    dialog.error = None;
    let change = OrganizationChange::DeleteFolder {
        id: dialog.id.clone(),
        revision: dialog.revision.clone(),
    };
    s.gate.busy = true;
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let result = client.change_organization(change).await.map(drop);
        app.update(move |s, _| landed(s, attempt, result));
    });
}

/// The delete `attempt` returned: it closes the dialog it started in, or shows why it failed. A
/// dialog closed or replaced since ignores it, as the gate already took changes again.
fn landed(s: &mut State, attempt: Attempt, result: AppResult<()>) {
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::DeleteFolder(dialog) = &mut window.dialog else {
        return;
    };
    if dialog.pending != Some(attempt) {
        return;
    }
    s.gate.busy = false;
    match result {
        Ok(()) => window.dialog = DialogState::None,
        Err(error) => {
            dialog.pending = None;
            dialog.error = Some(error.message);
        }
    }
}

#[cfg(test)]
mod tests;
