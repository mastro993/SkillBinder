//! "You changed this skill here", which a removal asks when it leaves copies edited in place: the
//! skill, the place, and the folders holding them, with Keep and Remove. Remove deletes the
//! copies and their edits; Keep leaves them, no longer managed. Closed without an answer, they
//! still show in the skill's own review.

use super::copies_review::{asked, library_copies};
use super::{DialogState, close, footer};
use crate::short_work;
use crate::state::{State, WindowState};
use rune::{El, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::dialog::PROMPT_WIDTH;
use skillbinder_design::tokens::text as style;
use skillbinder_proto::{AppResult, CopyChoice, ManagedCopy};

pub(crate) struct CopyChanged {
    /// The skill, the place, and the names of its folders holding the copies.
    detail: String,
    copies: Vec<ManagedCopy>,
}

/// Asks about the edited `copies` a removal left, which `detail` places. They count as asked, so
/// the review does not ask about them again. A dialog open by now keeps its place, and the review
/// asks once it closes.
pub(crate) fn ask(window: &mut WindowState, detail: String, copies: Vec<ManagedCopy>) {
    if matches!(window.dialog, DialogState::None) {
        window.asked.extend(copies.iter().map(asked));
        window.dialog = DialogState::CopyChanged(CopyChanged { detail, copies });
    }
}

pub(super) fn view(s: &State, dialog: &CopyChanged, k: &Kit, layer: &mut Vec<El>) {
    let answer = |label: &str, variant, choice| {
        Button::new(label)
            .variant(variant)
            .disabled(s.gate.blocked(&s.snapshot))
            .on_press(move |s: &mut State| resolve(s, choice))
            .build(k)
    };
    let keep = answer("Keep", ButtonVariant::Ghost, CopyChoice::Keep).key("changed-keep");
    let remove = answer("Remove", ButtonVariant::Danger, CopyChoice::Replace).key("changed-remove");
    let detail = text(dialog.detail.as_str())
        .key("changed-detail")
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .wrap();
    Dialog::new("copy-changed", "You changed this skill here")
        .open(true)
        .fit()
        .width(PROMPT_WIDTH)
        .body_padded(true)
        .on_close(close)
        .child(detail)
        .footer(footer(keep, remove))
        .build(k, layer);
}

/// Answers for every copy the dialog asks about that still waits; it closes once all have taken
/// the answer.
fn resolve(s: &mut State, choice: CopyChoice) {
    let window = s.window.as_ref();
    let Some(DialogState::CopyChanged(dialog)) = window.map(|window| &window.dialog) else {
        return;
    };
    let now = library_copies(&s.snapshot);
    let copies = dialog.copies.iter().filter(|copy| now.contains(copy));
    let copies: Vec<ManagedCopy> = copies.cloned().collect();
    let client = s.svc.client.clone();
    let answering = async move {
        for copy in &copies {
            client.resolve_copy(copy, choice).await?;
        }
        Ok(())
    };
    short_work::run(s, answering, answered);
}

/// Closes the dialog once its copies took the answer.
pub(crate) fn answered(s: &mut State, result: &AppResult<()>) {
    let Some(window) = &mut s.window else {
        return;
    };
    if result.is_ok() && matches!(window.dialog, DialogState::CopyChanged(_)) {
        window.dialog = DialogState::None;
    }
}
