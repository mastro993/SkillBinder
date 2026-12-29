use super::{name_order, scoped};
use skillbinder_proto::{
    AppSnapshot, Folder, FolderId, LibrarySnapshot, PresetId, Skill, Workspace,
};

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

/// The library skills in `folder`, or all of them, that `search`, lowercase, matches, by name.
pub(crate) fn searched<'a>(
    snapshot: &'a AppSnapshot,
    folder: Option<&FolderId>,
    search: &str,
) -> Vec<&'a Skill> {
    let Some(library) = &snapshot.library else {
        return Vec::new();
    };
    sorted(snapshot, |skill| scoped(skill, library, folder, search))
}

/// The library's folders in the order Library's tabs show them.
pub(crate) fn library_folders(library: &LibrarySnapshot) -> Vec<&Folder> {
    let mut folders: Vec<&Folder> = library.library.folders.iter().collect();
    folders.sort_by_key(|folder| folder.position);
    folders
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
