mod delete_folder;

pub(crate) use delete_folder::DeleteFolder;

use crate::state::State;
use rune::El;
use rune_kit::Kit;

#[derive(Default)]
pub(crate) enum DialogState {
    #[default]
    None,
    DeleteFolder(DeleteFolder),
}

impl DialogState {
    /// Whether the dialog's operation runs, which only its landing ends.
    pub(crate) fn holds(&self) -> bool {
        match self {
            DialogState::None => false,
            DialogState::DeleteFolder(dialog) => dialog.pending(),
        }
    }
}

pub(crate) fn view(s: &State, dialog: &DialogState, k: &Kit, layer: &mut Vec<El>) {
    match dialog {
        DialogState::None => {}
        DialogState::DeleteFolder(dialog) => delete_folder::view(s, dialog, k, layer),
    }
}

fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::None;
    }
}
