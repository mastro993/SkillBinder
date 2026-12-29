//! The Sync page's small dialogs: Change branch… (Y11), which connects the same remote on another
//! branch and checks it; Rename this device… (Y11), which names the device later changes carry;
//! and what Disconnect…, Discard, and Restore ask before they write (Y7, ADR 0040). Each stays up
//! while its operation runs and closes once it is done; a refusal shows in the error notice and
//! leaves it open. Restore ends with a toast whose Undo discards it.

use super::{DialogState, close, footer};
use crate::pages::sync::{
    CONNECT, MORE, copy, discard as discard_change, inactive, synchronize, working,
};
use crate::state::{State, WindowState};
use crate::{pages, short_work, toasts};
use rune::{El, TextEdit, Tx, col, text};
use rune_kit::{Button, ButtonVariant, Dialog, Field, Kit, TextInput};
use skillbinder_design::dialog::{CONFIRM_WIDTH, PROMPT_WIDTH};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{AppResult, AppSnapshot, ChangedSkill, RemoteConfig, SkillId, SyncAction};

const FIELD: &str = "sync-dialog-field";

pub(crate) struct SyncDialog {
    question: Question,
    /// What takes the focus back once the dialog closes unanswered.
    opener: String,
    /// Its operation runs.
    pending: bool,
}

#[derive(Clone)]
enum Question {
    Branch(TextEdit),
    Rename(TextEdit),
    Disconnect,
    Discard(ChangedSkill),
    Restore(Restoring),
}

/// A version History offers to restore, and when the change it was offered on was made.
#[derive(Clone, Debug)]
pub(crate) struct Restoring {
    pub(crate) slug: String,
    pub(crate) commit: String,
    /// The change removed the skill, so it comes back as it was before.
    pub(crate) removed: bool,
    pub(crate) day: String,
    pub(crate) time: String,
}

impl SyncDialog {
    pub(super) fn pending(&self) -> bool {
        self.pending
    }

    /// Whether what it asks about is gone, though not by its own operation: the remote, or the
    /// change Discard would undo, which it says by its kind.
    pub(super) fn is_gone(&self, snapshot: &AppSnapshot) -> bool {
        let sync = &snapshot.sync;
        let gone = match &self.question {
            Question::Discard(skill) => {
                let same = |c: &ChangedSkill| c.slug == skill.slug && c.kind == skill.kind;
                !sync.local.iter().any(same)
            }
            Question::Branch(_)
            | Question::Rename(_)
            | Question::Disconnect
            | Question::Restore(_) => sync.remote.is_none(),
        };
        gone && !self.pending
    }
}

fn open(s: &mut State, question: Question, opener: impl Into<String>) {
    if inactive(s) {
        return;
    }
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::Sync(Box::new(SyncDialog {
            question,
            opener: opener.into(),
            pending: false,
        }));
    }
}

/// Change branch…, from the ⋯ menu, on the branch that syncs.
pub(crate) fn change_branch(s: &mut State, tx: &mut Tx) {
    pages::close_menu(s);
    let Some(remote) = &s.snapshot.sync.remote else {
        return;
    };
    let branch = TextEdit::new(remote.branch.as_str());
    open(s, Question::Branch(branch), MORE);
    tx.focus_when_shown(FIELD, false);
}

/// Rename this device…, from the ⋯ menu, on its name.
pub(crate) fn rename_device(s: &mut State, tx: &mut Tx) {
    pages::close_menu(s);
    let name = TextEdit::new(s.snapshot.sync.device.as_str());
    open(s, Question::Rename(name), MORE);
    tx.focus_when_shown(FIELD, false);
}

/// Disconnect…, from the ⋯ menu.
pub(crate) fn disconnect(s: &mut State) {
    pages::close_menu(s);
    open(s, Question::Disconnect, MORE);
}

/// Asks before this device's change to `skill` goes, for the button keyed `opener`.
pub(crate) fn discard(s: &mut State, skill: ChangedSkill, opener: String) {
    open(s, Question::Discard(skill), opener);
}

/// Asks before a version comes back, for the button keyed `opener`.
pub(crate) fn restore(s: &mut State, version: Restoring, opener: String) {
    open(s, Question::Restore(version), opener);
}

fn open_in(window: Option<&mut WindowState>) -> Option<&mut SyncDialog> {
    match &mut window?.dialog {
        DialogState::Sync(dialog) => Some(dialog),
        _ => None,
    }
}

/// What a question reads and offers.
struct Asked {
    title: String,
    confirm: &'static str,
    danger: bool,
    width: f32,
    body: El,
}

fn asked(s: &State, dialog: &SyncDialog, k: &Kit) -> Asked {
    let disabled = dialog.pending;
    let confirms = |title: String, body: String, confirm, danger| Asked {
        title,
        confirm,
        danger,
        width: CONFIRM_WIDTH,
        body: text(body)
            .key("sync-dialog-body")
            .font(style::BODY_SM)
            .color(k.c.text_base)
            .wrap(),
    };
    let edits = |title: &str, confirm, body| Asked {
        title: title.to_owned(),
        confirm,
        danger: false,
        width: PROMPT_WIDTH,
        body,
    };
    match &dialog.question {
        Question::Branch(edit) => {
            let note = "SkillBinder checks the new branch right away. Your library does not \
                        change until you Sync.";
            let body = field(edit, "Branch", "Branch", note, disabled, k);
            edits("Change branch", "Change", body)
        }
        Question::Rename(edit) => {
            let note = "Changes you push from now on carry this name. Earlier ones keep theirs. \
                        It is visible to anyone who can read the remote.";
            let body = field(edit, "Name", "Device name", note, disabled, k);
            edits("Rename this device", "Rename", body)
        }
        Question::Disconnect => {
            let remote = s.snapshot.sync.remote.as_ref();
            let remote = remote.map_or_else(|| "the remote".to_owned(), RemoteConfig::address);
            let body = "This device stops syncing. Your library and the remote stay as they are, \
                        and you can connect again at any time.";
            let title = format!("Disconnect from {remote}?");
            confirms(title, body.to_owned(), "Disconnect", true)
        }
        Question::Discard(skill) => {
            let (title, body) = copy::discard_question(skill);
            confirms(title, body, "Discard", true)
        }
        Question::Restore(version) => {
            let Restoring {
                slug,
                removed,
                day,
                time,
                commit: _,
            } = version;
            let (title, body, confirm) = copy::restore_question(slug, *removed, day, time);
            confirms(title, body, confirm, false)
        }
    }
}

/// A dialog's one field labeled `label` over a muted `note`.
fn field(
    edit: &TextEdit,
    label: &str,
    placeholder: &str,
    note: &str,
    disabled: bool,
    k: &Kit,
) -> El {
    let input = TextInput::new(edit)
        .label(label)
        .placeholder(placeholder)
        .width(None)
        .disabled(disabled)
        .on_edit_opt(|s: &mut State| edit_of(s))
        .build(k)
        .key(FIELD);
    let note = text(note)
        .key("sync-dialog-note")
        .font(style::CAPTION)
        .color(k.c.text_muted)
        .wrap();
    col()
        .w_full()
        .gap(space::MD)
        .child(Field::new().label(label).control(input).build(k))
        .child(note)
}

fn edit_of(s: &mut State) -> Option<&mut TextEdit> {
    match &mut open_in(s.window.as_mut())?.question {
        Question::Branch(edit) | Question::Rename(edit) => Some(edit),
        Question::Disconnect | Question::Discard(_) | Question::Restore(_) => None,
    }
}

pub(super) fn view(s: &State, dialog: &SyncDialog, k: &Kit, layer: &mut Vec<El>) {
    let pending = dialog.pending;
    let Asked {
        title,
        confirm: label,
        danger,
        width,
        body,
    } = asked(s, dialog, k);
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .aria_disabled(pending)
        .on_press(close)
        .build(k)
        .key("sync-dialog-cancel");
    let button = match (pending, danger) {
        (true, _) => working(label, k),
        (false, true) => Button::new(label).variant(ButtonVariant::Danger),
        (false, false) => Button::new(label).variant(ButtonVariant::Submit),
    };
    let button = button
        .aria_disabled(inactive(s))
        .on_press(confirm)
        .build(k)
        .key("sync-dialog-confirm");
    // The operation can take its opener away: a discarded row, or the whole page.
    let returns = match (&dialog.question, pending) {
        (Question::Disconnect, true) => CONNECT,
        (_, true) => MORE,
        (_, false) => dialog.opener.as_str(),
    };
    Dialog::new("sync-dialog", title)
        .open(true)
        .fit()
        .width(width)
        .body_padded(true)
        .close_disabled(pending)
        .on_close(close)
        .focus_return(returns)
        .child(body)
        .footer(footer(cancel, button))
        .build(k, layer);
}

/// Carries the question out, unless anything blocks it.
fn confirm(s: &mut State) {
    if inactive(s) {
        return;
    }
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    let client = s.svc.client.clone();
    let typed = |edit: TextEdit| edit.text.trim().to_owned();
    let started = match dialog.question.clone() {
        Question::Branch(edit) => {
            let Some(remote) = &s.snapshot.sync.remote else {
                return;
            };
            let url = remote.url.clone();
            let branch = typed(edit);
            let connecting = async move {
                let remote = RemoteConfig { url, branch };
                client.connect_remote(remote).await.map(drop)
            };
            short_work::run(s, connecting, landed)
        }
        Question::Rename(edit) => {
            let name = typed(edit);
            short_work::run(s, async move { client.rename_device(name).await }, landed)
        }
        Question::Disconnect => synchronize(s, SyncAction::Disconnect, landed),
        Question::Discard(skill) => discard_change(s, SkillId(skill.slug), landed),
        Question::Restore(version) => {
            let (slug, restored) = (SkillId(version.slug.clone()), SkillId(version.slug));
            let restoring = async move { client.restore_skill(slug, version.commit).await };
            short_work::run(s, restoring, move |s, result| {
                landed(s, result);
                if let (Ok(()), Some(window)) = (result, &mut s.window) {
                    let message = format!("Restored {restored} · push to share it");
                    toasts::offer_discard(window, message, restored);
                }
            })
        }
    };
    if started && let Some(dialog) = open_in(s.window.as_mut()) {
        dialog.pending = true;
    }
}

/// The dialog's operation returned. The gate runs one at a time, so a pending dialog is its own.
fn landed(s: &mut State, result: &AppResult<()>) {
    let Some(dialog) = open_in(s.window.as_mut()).filter(|dialog| dialog.pending) else {
        return;
    };
    dialog.pending = false;
    if result.is_ok() {
        close(s);
    }
}
