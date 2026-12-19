//! The window's dialogs: at most one shows, over the page it opened on, and leaving the page
//! closes it. A dialog whose operation runs refuses Escape and outside clicks until it lands.

mod delete_folder;

pub(crate) use delete_folder::DeleteFolder;

use crate::state::State;
use rune::El;
use rune_kit::Kit;

/// The dialog the window shows, if any.
#[derive(Default)]
pub(crate) enum DialogState {
    #[default]
    None,
    DeleteFolder(DeleteFolder),
}

/// Adds the open dialog to the window's overlay `layer`.
pub(crate) fn view(s: &State, dialog: &DialogState, k: &Kit, layer: &mut Vec<El>) {
    match dialog {
        DialogState::None => {}
        DialogState::DeleteFolder(dialog) => delete_folder::view(s, dialog, k, layer),
    }
}

/// Closes the window's dialog: Cancel, or a dismissal the dialog took.
fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::None;
    }
}
