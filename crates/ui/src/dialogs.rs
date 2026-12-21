pub(crate) mod copies_review;
mod delete_folder;
pub(crate) mod import_skills;

pub(crate) use copies_review::Review;
pub(crate) use delete_folder::DeleteFolder;
pub(crate) use import_skills::ImportSkills;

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
}

impl DialogState {
    /// Whether the dialog's operation runs, which only its landing ends.
    pub(crate) fn holds(&self) -> bool {
        match self {
            DialogState::None => false,
            DialogState::DeleteFolder(dialog) => dialog.pending(),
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
    }
}

fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::None;
    }
}
