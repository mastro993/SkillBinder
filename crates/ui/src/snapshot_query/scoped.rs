//! The library skills a workspace holds, which its page lists.

use super::name_order;
use skillbinder_proto::{AppSnapshot, Skill, Workspace};

/// The library skills `workspace` holds, by name.
pub(crate) fn workspace_skills<'a>(
    snapshot: &'a AppSnapshot,
    workspace: &Workspace,
) -> Vec<&'a Skill> {
    sorted(snapshot, |skill| workspace.skills.contains_key(&skill.id))
}

/// The library skills `keep` keeps, by name.
fn sorted(snapshot: &AppSnapshot, keep: impl Fn(&Skill) -> bool) -> Vec<&Skill> {
    let mut skills: Vec<&Skill> = snapshot
        .library
        .iter()
        .flat_map(|library| &library.library.skills)
        .filter(|skill| keep(skill))
        .collect();
    skills.sort_by_cached_key(|skill| name_order(skill));
    skills
}

#[cfg(test)]
mod tests;
