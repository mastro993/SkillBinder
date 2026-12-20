use skillbinder_proto::{AppSnapshot, SkillId, UpdateOutcome};

pub(crate) const GIT_NEEDED: &str = "Sync and skill updates need Git 2.39 or newer.";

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
