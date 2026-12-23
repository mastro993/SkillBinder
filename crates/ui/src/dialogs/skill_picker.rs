//! The Add skill picker (ADR 0007): library skills added to one place at once, a workspace or the
//! global skill directory of your agents. It only adds; a skill the place holds shows ticked and
//! inactive. In a workspace each picked skill chooses its agents with pills, and an All pill
//! holds it for every agent the workspace uses, including later ones. One Add is one blocking
//! change under the progress strip.

mod list;
mod selected;
mod selection;
#[cfg(test)]
mod tests;
mod view;

pub(super) use view::view;

use super::DialogState;
use crate::activity::{Activity, Landing};
use crate::place::{Place, Resolved};
use crate::snapshot_query::library_skill;
use crate::state::{State, WindowState};
use crate::strip;
use rune::{TextEdit, Tx};
use selection::{Selection, change};
use skillbinder_proto::{AppSnapshot, FolderId};
use std::collections::BTreeSet;

pub(crate) struct SkillPicker {
    place: Place,
    search: TextEdit,
    /// The library folder chosen; none is All.
    folder: Option<FolderId>,
    selection: Selection,
    /// The key of the control that opened it, which takes the focus back once it closes.
    opener: &'static str,
}

impl SkillPicker {
    /// Whether the place it adds to is gone.
    pub(super) fn is_gone(&self, snapshot: &AppSnapshot) -> bool {
        Resolved::of(snapshot, &self.place).is_none()
    }
}

/// Opens the picker for `place` on an empty search, which takes the focus, and the whole
/// library. The focus returns to the control keyed `opener` once it closes. Nothing opens while
/// a change blocks the window.
pub(crate) fn open(s: &mut State, tx: &mut Tx, place: Place, opener: &'static str) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let Some(window) = &mut s.window else {
        return;
    };
    window.dialog = DialogState::SkillPicker(Box::new(SkillPicker {
        selection: Selection::new(&place),
        place,
        search: TextEdit::default(),
        folder: None,
        opener,
    }));
    tx.focus_when_shown("picker-search", false);
}

/// The open picker in `window`.
fn open_in(window: Option<&mut WindowState>) -> Option<&mut SkillPicker> {
    match &mut window?.dialog {
        DialogState::SkillPicker(picker) => Some(picker),
        _ => None,
    }
}

/// Runs `edit` on the open picker's selection with the directories its workspace uses, none for
/// your agents.
fn edit(s: &mut State, edit: impl FnOnce(&mut Selection, &BTreeSet<String>)) {
    let Some(picker) = open_in(s.window.as_mut()) else {
        return;
    };
    let uses = match Resolved::of(&s.snapshot, &picker.place) {
        Some(Resolved::Workspace(workspace)) => workspace.dirs.clone(),
        Some(Resolved::Agents { .. }) | None => BTreeSet::new(),
    };
    edit(&mut picker.selection, &uses);
}

/// Adds the picked skills still in the library as one blocking change, closing the picker.
fn add(s: &mut State) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::SkillPicker(mut picker) = std::mem::take(&mut window.dialog) else {
        return;
    };
    let selection = &mut picker.selection;
    selection.retain(|skill| library_skill(&s.snapshot, skill).is_some());
    let skills: Vec<String> = selection.skills().iter().map(|s| s.to_string()).collect();
    let place = Resolved::of(&s.snapshot, &picker.place);
    let Some(change) = place.and_then(|place| change(selection, &place)) else {
        return;
    };
    if skills.is_empty() {
        return;
    }
    let client = s.svc.client.clone();
    let adding = async move {
        client.add_skills(change).await?;
        Ok(Landing::default())
    };
    strip::block(s, Activity::Adding { skills }, adding, |_, _| {});
}
