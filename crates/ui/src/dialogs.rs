pub(crate) mod copies_review;
mod delete_folder;

pub(crate) use copies_review::Review;
pub(crate) use delete_folder::DeleteFolder;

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
}

impl DialogState {
    /// Whether the dialog's operation runs, which only its landing ends.
    pub(crate) fn holds(&self) -> bool {
        match self {
            DialogState::None => false,
            DialogState::DeleteFolder(dialog) => dialog.pending(),
            DialogState::CopiesReview(_) => false,
        }
    }
}

pub(crate) fn view(s: &State, dialog: &DialogState, k: &Kit, layer: &mut Vec<El>) {
    match dialog {
        DialogState::None => {}
        DialogState::DeleteFolder(dialog) => delete_folder::view(s, dialog, k, layer),
        DialogState::CopiesReview(review) => copies_review::view(s, review, k, layer),
    }
}

fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::None;
    }
}
