//! Delete preset: asks before a preset goes, saying how many skills it holds, which stay in the
//! library. Deleting the active preset activates Default in the same change, so the dialog says
//! what that adds and removes for your agents, and the change runs under the progress strip
//! (ADR 0007); deleting another preset runs in the dialog.

use super::{DialogState, close};
use crate::activity::{Activity, Landing};
use crate::presets::switch_note;
use crate::short_work;
use crate::state::State;
use crate::strip::block;
use rune::machine::Attempt;
use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{AppResult, DeletePreview, OrganizationChange, PresetId};

pub(crate) struct DeletePreset {
    preview: DeletePreview,
    pending: Option<Attempt>,
    error: Option<String>,
}

impl DeletePreset {
    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
}

/// Delete…: reads what deleting preset `id` changes, then asks. A refused read shows in the
/// error notice.
pub(crate) fn ask(s: &mut State, id: PresetId) {
    if let Some(window) = &mut s.window {
        window.sidebar.close_menu();
    }
    let client = s.svc.client.clone();
    let reading = async move { client.preview_delete(id).await };
    short_work::run(s, reading, |s, read| {
        if let (Ok(preview), Some(window)) = (read, &mut s.window) {
            window.dialog = DialogState::DeletePreset(DeletePreset {
                preview: preview.clone(),
                pending: None,
                error: None,
            });
        }
    });
}

pub(super) fn view(s: &State, dialog: &DeletePreset, k: &Kit, layer: &mut Vec<El>) {
    let preview = &dialog.preview;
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
                .key("preset-delete-cancel"),
        )
        .child(
            Button::new("Delete preset")
                .variant(ButtonVariant::Danger)
                .disabled(pending || s.gate.blocked(&s.snapshot))
                .on_press(confirm)
                .build(k)
                .key("preset-delete-confirm"),
        );
    let mut body = col().gap(space::MD).padding(space::XL).child(
        text(format!(
            "Delete {}? Its {} skills stay in the library.",
            preview.preset.name, preview.affected_skills
        ))
        .font(style::BODY_MD),
    );
    if let Some(switch) = &preview.switch {
        let note = text(switch_note(switch)).key("preset-delete-switch");
        body = body.child(note.font(style::BODY_SM).color(k.c.text_muted));
    }
    if let Some(error) = &dialog.error {
        body = body.child(
            text(error.as_str())
                .font(style::BODY_SM)
                .color(k.c.danger.fg),
        );
    }
    Dialog::new("delete-preset", "Delete preset")
        .open(true)
        .fit()
        .close_disabled(pending)
        .on_close(close)
        .focus_return(format!("preset-{}", preview.preset.id))
        .child(body)
        .footer(footer)
        .build(k, layer);
}

/// Delete preset: the active preset goes under the progress strip, which Default's activation
/// ends; another preset goes in the dialog, which closes once it is gone.
fn confirm(s: &mut State) {
    let blocked = s.gate.blocked(&s.snapshot);
    let Some(DialogState::DeletePreset(dialog)) = s.window.as_mut().map(|w| &mut w.dialog) else {
        return;
    };
    if blocked || dialog.pending.is_some() {
        return;
    }
    let preview = &dialog.preview;
    let change = OrganizationChange::DeletePreset {
        id: preview.preset.id.clone(),
        revision: preview.revision.clone(),
    };
    let client = s.svc.client.clone();
    if preview.switch.is_some() {
        let activity = Activity::DeletingActive {
            preset: preview.preset.name.clone(),
        };
        close(s);
        let deleting = async move {
            let changed = client.change_organization(change).await;
            changed.map(|_| Landing::default())
        };
        block(s, activity, deleting, |_, _| {});
        return;
    }
    let attempt = s.attempts.next();
    dialog.pending = Some(attempt);
    dialog.error = None;
    s.gate.attempt = Some(attempt);
    let app = s.svc.app.clone();
    s.svc.client.runtime().spawn(async move {
        let result = client.change_organization(change).await.map(drop);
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
    let DialogState::DeletePreset(dialog) = &mut window.dialog else {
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
