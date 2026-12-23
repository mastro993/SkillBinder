//! Removing a skill from one place, and its Undo. A removal saves at once, as the window's short
//! work; once it lands, the toast "Removed <slug>" offers Undo, which saves the place's previous
//! choice again. A preset's choice goes back to that preset, even once another one is active. A
//! removal that leaves a copy edited in place asks what to do with it instead (ADR 0007).

use crate::dialogs::copies_review::library_copies;
use crate::dialogs::copy_changed;
use crate::pages::library::copies::agent_rows;
use crate::pages::library::targets::{held, toggled};
use crate::pages::workspace::targets::folders;
use crate::place::{Place, Resolved};
use crate::presets::active_preset;
use crate::short_work;
use crate::snapshot_query::{Entry, library_skill};
use crate::state::{State, WindowState};
use crate::toasts;
use skillbinder_client::Client;
use skillbinder_proto::{
    AppResult, AppSnapshot, CopyState, ManagedCopy, OrganizationChange, PresetId, SkillId, Targets,
    WorkspaceId, WorkspaceTargets,
};
use std::collections::BTreeMap;

/// What a place holds a skill for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    /// A workspace's folders, or none: the skill is not on there.
    Workspace {
        id: WorkspaceId,
        skill: SkillId,
        targets: Option<WorkspaceTargets>,
    },
    /// A preset's agents. An empty list takes the skill out of the preset.
    Preset {
        id: PresetId,
        skill: SkillId,
        targets: Targets,
    },
}

impl Choice {
    async fn save(self, client: Client) -> AppResult<()> {
        match self {
            Self::Workspace { id, skill, targets } => {
                client.set_workspace_skill(id, skill, targets).await
            }
            Self::Preset { id, skill, targets } => {
                let change = OrganizationChange::SetTargets { id, skill, targets };
                client.change_organization(change).await.map(drop)
            }
        }
    }

    /// Whether `snapshot` can still take it: its skill and its place are there, and a workspace's
    /// folder is not missing, which the engine would refuse.
    fn fits(&self, snapshot: &AppSnapshot) -> bool {
        let (skill, placed) = match self {
            Self::Workspace { id, skill, .. } => {
                let mut workspaces = snapshot.workspaces.iter();
                (skill, workspaces.any(|w| &w.id == id && !w.missing))
            }
            Self::Preset { id, skill, .. } => {
                let library = snapshot.library.iter();
                let mut presets = library.flat_map(|library| &library.library.presets);
                (skill, presets.any(|preset| &preset.id == id))
            }
        };
        placed && library_skill(snapshot, skill).is_some()
    }
}

/// What removing a skill from a place saves, and what its Undo saves back.
#[derive(Debug, PartialEq, Eq)]
struct Removal {
    saved: Choice,
    undo: Choice,
    /// The place's name.
    place: String,
    /// The place's folders by resolved directory, each with its name where the place has several.
    folders: BTreeMap<String, Option<String>>,
}

/// The removal of `skill` from `place`, or `None` while nothing holds it there, as a press on a
/// stale page would find. From all of a preset's agents, the entry becomes your other agents;
/// from a list, the list without every agent reading the directory.
fn plan(snapshot: &AppSnapshot, place: &Place, skill: &SkillId) -> Option<Removal> {
    match Resolved::of(snapshot, place)? {
        Resolved::Workspace(workspace) => {
            let previous = workspace.skills.get(skill)?;
            let choice = |targets| Choice::Workspace {
                id: workspace.id.clone(),
                skill: skill.clone(),
                targets,
            };
            let folders = folders(&snapshot.agents, workspace, &snapshot.home);
            let named = |folder: Entry| (folder.row.resolved, Some(folder.row.name));
            Some(Removal {
                saved: choice(None),
                undo: choice(Some(previous.clone())),
                place: workspace.name.clone(),
                folders: folders.into_iter().map(named).collect(),
            })
        }
        Resolved::Agents { row, ids } => {
            let preset = active_preset(snapshot)?;
            let previous = library_skill(snapshot, skill)?.presets.get(&preset.id)?;
            if !held(Some(previous), &ids) {
                return None;
            }
            let rows = agent_rows(&snapshot.agents, &snapshot.home);
            let every: Vec<String> = rows.into_iter().flat_map(|row| row.ids).collect();
            let choice = |targets| Choice::Preset {
                id: preset.id.clone(),
                skill: skill.clone(),
                targets,
            };
            Some(Removal {
                saved: choice(toggled(Some(previous), &ids, &every)),
                undo: choice(previous.clone()),
                place: row.name,
                folders: BTreeMap::from([(row.resolved, None)]),
            })
        }
    }
}

/// Delete: removes `skill` from `place` at once, unless anything blocks it.
pub(crate) fn remove(s: &mut State, place: &Place, skill: &SkillId) {
    let Some(removal) = plan(&s.snapshot, place, skill) else {
        return;
    };
    let (client, saved) = (s.svc.client.clone(), removal.saved.clone());
    let removing = async move {
        saved.save(client.clone()).await?;
        Ok(client.snapshot())
    };
    let skill = skill.clone();
    short_work::run(s, removing, move |s, result| {
        if let (Ok(after), Some(window)) = (result, &mut s.window) {
            removed(window, removal, skill, library_copies(after));
        }
    });
}

/// `removal` of `skill` landed and left `copies`: one edited in its folders asks Keep or Remove,
/// and otherwise the toast offers Undo.
fn removed(window: &mut WindowState, removal: Removal, skill: SkillId, copies: &[ManagedCopy]) {
    let Removal {
        undo,
        place,
        folders,
        ..
    } = removal;
    let left: Vec<&ManagedCopy> = copies
        .iter()
        .filter(|copy| copy.skill == skill && folders.contains_key(&copy.directory))
        .filter(|copy| copy.state == CopyState::Edited { active: false })
        .collect();
    if left.is_empty() {
        toasts::offer_undo(window, format!("Removed {skill}"), undo);
        return;
    }
    let names = left
        .iter()
        .filter_map(|copy| folders[&copy.directory].clone());
    let detail: Vec<String> = [skill.to_string(), place]
        .into_iter()
        .chain(names)
        .collect();
    copy_changed::ask(
        window,
        detail.join(" · "),
        left.into_iter().cloned().collect(),
    );
}

/// Undo: saves `choice` again, unless its place or skill is gone. While anything blocks it saves
/// nothing and returns `false`, so the toast stays for another try.
pub(crate) fn restore(s: &mut State, choice: &Choice) -> bool {
    if !choice.fits(&s.snapshot) {
        return true;
    }
    let saving = choice.clone().save(s.svc.client.clone());
    short_work::run(s, saving, |_, _| {})
}

#[cfg(test)]
mod tests;
