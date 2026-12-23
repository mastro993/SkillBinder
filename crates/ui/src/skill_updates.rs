//! What the pages, the menu bar menu, and the command line say about skill updates, and where an
//! update's outcome lands.

use crate::pages::skill;
use crate::state::State;
use skillbinder_proto::{AppSnapshot, SkillId, SkillUpdate, UpdateOutcome};

pub(crate) const GIT_NEEDED: &str = "Sync and skill updates need Git 2.39 or newer.";
/// Why checking for updates, and updating, is unavailable without Git.
pub(crate) const CHECK_NEEDS_GIT: &str = "Install Git to check for updates";

/// Whether skill `id` has an update.
pub(crate) fn has_update(snapshot: &AppSnapshot, id: &SkillId) -> bool {
    let update = snapshot.updates.get(id);
    update.is_some_and(SkillUpdate::available)
}

/// The library skills with an update, in slug order.
pub(crate) fn available(snapshot: &AppSnapshot) -> Vec<SkillId> {
    snapshot
        .updates
        .iter()
        .filter(|(_, update)| update.available())
        .map(|(id, _)| id.clone())
        .collect()
}

pub(crate) fn fetch_failed(id: &SkillId, reason: &str) -> String {
    format!("Couldn't fetch {id}'s source: {reason}")
}

/// "Updated 2 · 1 failed".
pub(crate) fn summary(outcome: &UpdateOutcome) -> String {
    format!(
        "Updated {} · {} failed",
        outcome.updated.len(),
        outcome.failed.len()
    )
}

/// Shows `outcome` on the window's page until the page changes; an updated skill's page reads its
/// new content.
pub(crate) fn show_outcome(s: &mut State, outcome: UpdateOutcome) {
    for id in &outcome.updated {
        skill::changed(s, id);
    }
    if let Some(window) = &mut s.window {
        window.update_outcome = Some(outcome);
    }
}
