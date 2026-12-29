//! Remove one of your repositories (R4): a short confirmation, then the toast "Removed
//! <owner/repo>" with Undo, which restores it with its last listing and no network. Skills
//! installed from it stay in the library.

use super::{DialogState, close, footer};
use crate::state::State;
use crate::{short_work, toasts};
use rune::{El, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::dialog::CONFIRM_WIDTH;
use skillbinder_design::tokens::text as style;
use skillbinder_proto::{Repository, owner_repo};

pub(crate) struct RemoveRepository {
    repository: Repository,
    /// The Remove button that asked, which takes the focus back once the dialog closes.
    opener: String,
    pending: bool,
}

impl RemoveRepository {
    pub(super) fn pending(&self) -> bool {
        self.pending
    }
}

/// Asks before `repository` goes, for the button keyed `opener`.
pub(crate) fn ask(s: &mut State, repository: Repository, opener: String) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::RemoveRepository(Box::new(RemoveRepository {
            repository,
            opener,
            pending: false,
        }));
    }
}

pub(super) fn view(s: &State, dialog: &RemoveRepository, k: &Kit, layer: &mut Vec<El>) {
    let pending = dialog.pending;
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .aria_disabled(pending)
        .on_press(close)
        .build(k)
        .key("remove-repository-cancel");
    let remove = Button::new("Remove")
        .variant(ButtonVariant::Danger)
        .aria_disabled(pending || s.gate.blocked(&s.snapshot))
        .on_press(remove)
        .build(k)
        .key("remove-repository-confirm");
    let note = text("Installed skills stay in your library.")
        .key("remove-repository-note")
        .font(style::BODY_SM)
        .color(k.c.text_base)
        .wrap();
    let name = owner_repo(&dialog.repository.url);
    Dialog::new("remove-repository", format!("Remove {name}?"))
        .open(true)
        .fit()
        .width(CONFIRM_WIDTH)
        .body_padded(true)
        .close_disabled(pending)
        .on_close(close)
        .focus_return(dialog.opener.as_str())
        .child(note)
        .footer(footer(cancel, remove))
        .build(k, layer);
}

/// Removes the repository as the window's short work; a refusal shows in the error notice.
fn remove(s: &mut State) {
    let Some(repository) = open_in(s).map(|dialog| dialog.repository.clone()) else {
        return;
    };
    let (client, id) = (s.svc.client.clone(), repository.id.clone());
    let removing = async move { client.remove_repository(id).await };
    let started = short_work::run(s, removing, move |s, result| {
        landed(s, repository, result.is_ok());
    });
    if started && let Some(dialog) = open_in(s) {
        dialog.pending = true;
    }
}

fn open_in(s: &mut State) -> Option<&mut RemoveRepository> {
    match &mut s.window.as_mut()?.dialog {
        DialogState::RemoveRepository(dialog) => Some(dialog),
        _ => None,
    }
}

/// `repository` was removed: the dialog closes, Explore forgets it, and the toast offers Undo.
fn landed(s: &mut State, repository: Repository, removed: bool) {
    if let Some(dialog) = open_in(s) {
        dialog.pending = false;
    }
    let Some(window) = s.window.as_mut().filter(|_| removed) else {
        return;
    };
    if matches!(window.dialog, DialogState::RemoveRepository(_)) {
        window.dialog = DialogState::None;
    }
    window.pages.explore.forget(&repository.id);
    let message = format!("Removed {}", owner_repo(&repository.url));
    toasts::offer_repository(window, message, repository);
}
