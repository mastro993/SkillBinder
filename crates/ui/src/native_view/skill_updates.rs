//! Skill updates as every surface says them: which library skills have one, how an Update all
//! ended, why a source couldn't be fetched, and what needs Git.

use skillbinder_proto::{AppSnapshot, SkillId, UpdateOutcome};

/// What Settings' Git row says while Git is missing or too old, and what the command says
/// when a command needs it.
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

/// "Updated 2 · 1 failed".
pub(crate) fn summary(outcome: &UpdateOutcome) -> String {
    format!(
        "Updated {} · {} failed",
        outcome.updated.len(),
        outcome.failed.len()
    )
}

/// Why `id`'s changes can't be shown: "Couldn't fetch <slug>'s source: <reason>", which the
/// dialog and `update --diff` both say.
pub(crate) fn fetch_failed(id: &SkillId, reason: &str) -> String {
    format!("Couldn't fetch {id}'s source: {reason}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_counts_updated_and_failed_skills() {
        let id = |slug: &str| SkillId(slug.to_owned());
        let outcome = UpdateOutcome {
            updated: vec![id("a"), id("b")],
            failed: vec![id("c")],
        };
        assert_eq!(summary(&outcome), "Updated 2 · 1 failed");
    }
}
