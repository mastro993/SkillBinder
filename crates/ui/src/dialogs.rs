pub(crate) mod copies_review;
mod delete_folder;
pub(crate) mod delete_preset;
pub(crate) mod import_skills;
pub(crate) mod remove_workspace;
pub(crate) mod update_review;

pub(crate) use copies_review::Review;
pub(crate) use delete_folder::DeleteFolder;
pub(crate) use import_skills::ImportSkills;
pub(crate) use update_review::UpdateReview;

use crate::state::State;
use rune::El;
use rune_kit::Kit;

#[derive(Default)]
pub(crate) enum DialogState {
    #[default]
    None,
    DeleteFolder(DeleteFolder),
    /// The review of the copies that wait for the user.
    CopiesReview(Review),
    ImportSkills(Box<ImportSkills>),
    DeletePreset(delete_preset::DeletePreset),
    RemoveWorkspace(remove_workspace::RemoveWorkspace),
    /// The changes one skill's update makes, before it lands (ADR 0037).
    UpdateReview(UpdateReview),
}

impl DialogState {
    /// Whether the dialog's operation runs, which only its landing ends.
    pub(crate) fn holds(&self) -> bool {
        match self {
            DialogState::None => false,
            DialogState::DeleteFolder(dialog) => dialog.pending(),
            DialogState::DeletePreset(dialog) => dialog.pending(),
            DialogState::RemoveWorkspace(dialog) => dialog.pending(),
            DialogState::UpdateReview(dialog) => dialog.updating(),
            DialogState::CopiesReview(_) | DialogState::ImportSkills(_) => false,
        }
    }
}

/// The open dialog, in a window `window` wide and tall.
pub(crate) fn view(
    s: &State,
    dialog: &DialogState,
    window: (f32, f32),
    k: &Kit,
    layer: &mut Vec<El>,
) {
    match dialog {
        DialogState::None => {}
        DialogState::DeleteFolder(dialog) => delete_folder::view(s, dialog, k, layer),
        DialogState::CopiesReview(review) => copies_review::view(s, review, k, layer),
        DialogState::ImportSkills(dialog) => import_skills::view(s, dialog, window, k, layer),
        DialogState::DeletePreset(dialog) => delete_preset::view(s, dialog, k, layer),
        DialogState::RemoveWorkspace(dialog) => remove_workspace::view(s, dialog, k, layer),
        DialogState::UpdateReview(dialog) => update_review::view(s, dialog, window, k, layer),
    }
}

fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::None;
    }
}
