//! Skill updates as every surface says them: which library skills have one, why a source couldn't
//! be fetched, and what needs Git.

use skillbinder_proto::{AppSnapshot, SkillId};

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

/// Why `id`'s changes can't be shown: "Couldn't fetch <slug>'s source: <reason>", which the
/// dialog and `update --diff` both say.
pub(crate) fn fetch_failed(id: &SkillId, reason: &str) -> String {
    format!("Couldn't fetch {id}'s source: {reason}")
}
