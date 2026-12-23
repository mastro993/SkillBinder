//! "Remove <skill> from <workspace>?", which unticking a skill's last folder in its agents menu
//! asks. Remove removes it as the row's Delete does, with Undo.

use super::{DialogState, close, footer, workspace_name};
use crate::place::Place;
use crate::removal;
use crate::state::State;
use rune::El;
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::dialog::CONFIRM_WIDTH;
use skillbinder_proto::{SkillId, WorkspaceId};

pub(crate) struct RemoveFromWorkspace {
    workspace: WorkspaceId,
    skill: SkillId,
}

/// Asks before `skill` leaves `workspace`.
pub(crate) fn ask(s: &mut State, workspace: WorkspaceId, skill: SkillId) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::RemoveFromWorkspace(RemoveFromWorkspace { workspace, skill });
    }
}

pub(super) fn view(s: &State, dialog: &RemoveFromWorkspace, k: &Kit, layer: &mut Vec<El>) {
    let RemoveFromWorkspace { workspace, skill } = dialog;
    let name = workspace_name(s, workspace);
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Ghost)
        .on_press(close)
        .build(k)
        .key("remove-skill-cancel");
    let (place, removed) = (Place::Workspace(workspace.clone()), skill.clone());
    let remove = Button::new("Remove")
        .variant(ButtonVariant::Danger)
        .disabled(s.gate.blocked(&s.snapshot))
        .on_press(move |s: &mut State| {
            close(s);
            removal::remove(s, &place, &removed);
        })
        .build(k)
        .key("remove-skill-confirm");
    Dialog::new("remove-skill", format!("Remove {skill} from {name}?"))
        .open(true)
        .fit()
        .width(CONFIRM_WIDTH)
        .on_close(close)
        .focus_return(format!("workspace-agents-{skill}"))
        .footer(footer(cancel, remove))
        .build(k, layer);
}
