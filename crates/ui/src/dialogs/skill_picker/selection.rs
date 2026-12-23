//! What the picker adds: the picked skills in pick order, a workspace's with the pills that say
//! which agents hold each, and the one change Add saves for them.

use crate::place::{Place, Resolved};
use skillbinder_proto::{AddSkills, SkillId, WorkspaceTargets};
use std::collections::BTreeSet;

/// The agents a workspace card holds its skill for: `all` holds it for every directory the
/// workspace uses, including later ones; otherwise exactly the ticked `dirs`. While `all` is on,
/// every directory the workspace uses is ticked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Pills {
    pub all: bool,
    pub dirs: BTreeSet<String>,
}

impl Pills {
    /// A new card's pills: All on with the directories the workspace `uses` ticked, or, in a
    /// workspace that uses none, the pills `last` ticked.
    pub(super) fn start(uses: &BTreeSet<String>, last: &BTreeSet<String>) -> Self {
        let dirs = if uses.is_empty() { last } else { uses };
        Self {
            all: true,
            dirs: dirs.clone(),
        }
    }

    /// Whether the pill reading `group`, directories that resolve to one folder, is ticked.
    pub(super) fn ticked(&self, group: &[String]) -> bool {
        group.iter().any(|dir| self.dirs.contains(dir))
    }

    /// Ticks or unticks the pill reading `group`. Unticking a directory the workspace uses turns
    /// All off; ticking one it does not use yet leaves All as it is.
    pub(super) fn toggle(&mut self, group: &[String], uses: &BTreeSet<String>) {
        if self.ticked(group) {
            for dir in group {
                self.dirs.remove(dir);
            }
            if group.iter().any(|dir| uses.contains(dir)) {
                self.all = false;
            }
        } else {
            self.dirs.extend(group.iter().cloned());
        }
    }

    /// Turns All off, keeping the ticked pills, or on, ticking every directory the workspace uses.
    pub(super) fn toggle_all(&mut self, uses: &BTreeSet<String>) {
        self.all = !self.all;
        if self.all {
            self.dirs.extend(uses.iter().cloned());
        }
    }
}

/// The picked skills, in pick order: a workspace's with their pills, or your agents'.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Selection {
    Workspace {
        cards: Vec<(SkillId, Pills)>,
        /// The pills last ticked, which each new pick starts with in a workspace that uses no
        /// agent yet.
        last: BTreeSet<String>,
    },
    Agent(Vec<SkillId>),
}

impl Selection {
    /// Nothing picked yet for `place`.
    pub(super) fn new(place: &Place) -> Self {
        match place {
            Place::Workspace(_) => Self::Workspace {
                cards: Vec::new(),
                last: BTreeSet::new(),
            },
            Place::Agent(_) | Place::Universal => Self::Agent(Vec::new()),
        }
    }

    pub(super) fn skills(&self) -> Vec<&SkillId> {
        match self {
            Self::Workspace { cards, .. } => cards.iter().map(|(skill, _)| skill).collect(),
            Self::Agent(skills) => skills.iter().collect(),
        }
    }

    /// Picks `skill`, or drops it when it is picked. A workspace's new card starts with
    /// [`Pills::start`] for the directories it `uses`.
    pub(super) fn pick(&mut self, skill: SkillId, uses: &BTreeSet<String>) {
        match self {
            Self::Agent(skills) => match skills.iter().position(|held| held == &skill) {
                Some(index) => {
                    skills.remove(index);
                }
                None => skills.push(skill),
            },
            Self::Workspace { cards, last } => {
                match cards.iter().position(|(held, _)| held == &skill) {
                    Some(index) => {
                        cards.remove(index);
                    }
                    None => cards.push((skill, Pills::start(uses, last))),
                }
            }
        }
    }

    /// Changes the pills of `skill`'s card with `edit`, remembering what they tick.
    pub(super) fn edit_pills(&mut self, skill: &SkillId, edit: impl FnOnce(&mut Pills)) {
        let Self::Workspace { cards, last } = self else {
            return;
        };
        if let Some((_, pills)) = cards.iter_mut().find(|(held, _)| held == skill) {
            edit(pills);
            last.clone_from(&pills.dirs);
        }
    }

    pub(super) fn contains(&self, skill: &SkillId) -> bool {
        self.skills().contains(&skill)
    }

    /// Keeps the picked skills `keep` keeps.
    pub(super) fn retain(&mut self, keep: impl Fn(&SkillId) -> bool) {
        match self {
            Self::Workspace { cards, .. } => cards.retain(|(skill, _)| keep(skill)),
            Self::Agent(skills) => skills.retain(|skill| keep(skill)),
        }
    }

    /// Why Add is disabled: nothing is picked, or a picked skill has no agent ticked, the first
    /// in pick order.
    pub(super) fn blocked(&self) -> Option<String> {
        if self.skills().is_empty() {
            return Some("Select skills".to_owned());
        }
        let Self::Workspace { cards, .. } = self else {
            return None;
        };
        cards
            .iter()
            .find(|(_, pills)| pills.dirs.is_empty())
            .map(|(skill, _)| format!("Pick an agent for {skill}"))
    }
}

/// What Add saves for `selection`: each skill for the agents of `place`, or, in a workspace, for
/// all agents while its All pill is on and otherwise exactly its ticked directories, which join
/// the workspace's agents when it does not use them yet. `None` when the picks were made for the
/// other kind of place.
pub(super) fn change(selection: &Selection, place: &Resolved) -> Option<AddSkills> {
    match (selection, place) {
        (Selection::Agent(skills), Resolved::Agents { ids, .. }) => {
            let agents: BTreeSet<String> = ids.iter().cloned().collect();
            let skills = skills.iter().map(|skill| (skill.clone(), agents.clone()));
            Some(AddSkills::YourAgents {
                skills: skills.collect(),
            })
        }
        (Selection::Workspace { cards, .. }, Resolved::Workspace(workspace)) => {
            let ticked = cards.iter().flat_map(|(_, pills)| &pills.dirs);
            let new = ticked.filter(|dir| !workspace.dirs.contains(*dir));
            let skills = cards.iter().map(|(skill, pills)| {
                let targets = match pills.all {
                    true => WorkspaceTargets::AllAgents,
                    false => WorkspaceTargets::Dirs(pills.dirs.clone()),
                };
                (skill.clone(), targets)
            });
            Some(AddSkills::Workspace {
                id: workspace.id.clone(),
                dirs: new.cloned().collect(),
                skills: skills.collect(),
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
