use super::name_order;
use skillbinder_proto::{AppSnapshot, PresetId, Skill, Workspace};

/// The library skills `workspace` holds, by name.
pub(crate) fn workspace_skills<'a>(
    snapshot: &'a AppSnapshot,
    workspace: &Workspace,
) -> Vec<&'a Skill> {
    sorted(snapshot, |skill| workspace.skills.contains_key(&skill.id))
}

/// The library skills the page of your agents `ids` lists: those the `active` preset holds for
/// any of them, by name. The sidebar counts the same list.
pub(crate) fn agent_skills<'a>(
    snapshot: &'a AppSnapshot,
    active: &PresetId,
    ids: &[String],
) -> Vec<&'a Skill> {
    sorted(snapshot, |skill| {
        let targets = skill.presets.get(active);
        targets.is_some_and(|targets| ids.iter().any(|id| targets.includes(id)))
    })
}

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
