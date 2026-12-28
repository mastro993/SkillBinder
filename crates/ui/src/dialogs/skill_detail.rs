//! A skill's detail dialog over Explore, at the Import skills dialog's size (P1). Opening it
//! fetches the skill's files and SKILL.md from its source with Git (ADR 0014), and a skills.sh
//! result's folder first: once found, the dialog shows its skill. Its preview is dropped once it
//! closes, so its cache may be pruned.

mod about;
mod files;
#[cfg(test)]
mod tests;
mod view;

pub(super) use view::view;

use super::DialogState;
use crate::pages::explore::query::{Found, Offer, preview_state};
use crate::pages::explore::row_key;
use crate::state::State;
use rune::Tx;
use rune_kit::{FileNode, TreeModel};
use skillbinder_proto::{CatalogPreview, PreviewState, Resolution, result_key};
use std::sync::Arc;

/// The open detail dialog.
pub(crate) struct SkillDetail {
    offer: Offer,
    /// The card or row that opened it, which takes the focus back once it closes.
    opener: String,
}

/// What the state keeps for the dialog: whether its preview is open in the projection, and the
/// file tree the loaded preview fills.
#[derive(Default)]
pub(crate) struct Preview {
    open: bool,
    /// The preview whose files `files` holds.
    listed: Option<Arc<CatalogPreview>>,
    files: TreeModel<FileNode<()>>,
}

/// Opens `offer`'s dialog from the card or row keyed `opener`, and fetches its preview, or the
/// folder of a skills.sh result. Close takes the focus, not Install before it, so a key pressed
/// too long installs nothing.
pub(crate) fn open(s: &mut State, offer: Offer, opener: String, tx: &mut Tx) {
    let Some(window) = &mut s.window else {
        return;
    };
    match &offer {
        Offer::Skill(skill) => s.svc.client.preview(skill),
        Offer::SkillsSh(result) => s.svc.client.resolve(result.clone()),
    }
    s.preview = Preview {
        open: true,
        ..Preview::default()
    };
    window.dialog = DialogState::SkillDetail(Box::new(SkillDetail { offer, opener }));
    // Kit's keys for the dialog's panel and its close button.
    tx.focus_when_shown_in("skill-detail-dialog", "close", false);
}

/// Whether `found`'s dialog is open.
pub(crate) fn shows(s: &State, found: Found) -> bool {
    match s.window.as_ref().map(|window| &window.dialog) {
        Some(DialogState::SkillDetail(detail)) => detail.offer.found().key() == found.key(),
        _ => false,
    }
}

/// Keeps the dialog in step with the state, each frame: a closed one drops its preview, a
/// skills.sh result whose folder was found shows its skill and fetches its preview, and a
/// preview that loaded fills the file tree.
pub(crate) fn follow(s: &mut State) {
    let dialog = s.window.as_mut().map(|window| &mut window.dialog);
    let Some(DialogState::SkillDetail(detail)) = dialog else {
        if std::mem::take(&mut s.preview.open) {
            s.svc.client.close_preview();
        }
        return;
    };
    let explore = &s.snapshot.explore;
    if let Offer::SkillsSh(result) = &detail.offer
        && let Some(Resolution::Resolved(skill)) = explore.resolutions.get(&result_key(result))
    {
        s.svc.client.preview(skill);
        // Its row shows the skill found now, under the skill's key.
        detail.opener = row_key(Found::Skill(skill));
        detail.offer = Offer::Skill(skill.as_ref().clone());
    }
    let Offer::Skill(skill) = &detail.offer else {
        return;
    };
    if let Some(PreviewState::Loaded(preview)) = preview_state(&s.snapshot, skill)
        && s.preview.listed.as_ref() != Some(preview)
    {
        s.preview.files = files::tree(&preview.files);
        s.preview.listed = Some(preview.clone());
    }
}

/// Fetches the open dialog's preview again, or looks for its result's folder again: Retry, and
/// once Git is found, which an earlier preview had to do without.
pub(crate) fn retry(s: &mut State) {
    let dialog = s.window.as_ref().map(|window| &window.dialog);
    let Some(DialogState::SkillDetail(detail)) = dialog else {
        return;
    };
    match &detail.offer {
        Offer::Skill(_) => s.svc.client.retry_preview(),
        Offer::SkillsSh(result) => s.svc.client.resolve(result.clone()),
    }
}
