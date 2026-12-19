//! The Import skills dialog's list (design D3 to D8, I5 to I8): each found skill not in library
//! and not ignored once, grouped under Your agents and each workspace, with the plan item that
//! imports it, and the ticks over them by key.

use super::found::{FoundSkill, found_skills};
use skillbinder_proto::{
    Candidate, CandidateId, FoundImport, ImportItem, MAX_IMPORT, ValidationStatus, Workspace,
    WorkspaceId,
};
use std::collections::{BTreeMap, BTreeSet};

/// Where a group's skills were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// Your agents' global skill directories, and anywhere no workspace reads.
    Agents,
    Workspace(WorkspaceId),
}

impl Place {
    /// The group's name: `Your agents`, or the workspace's.
    pub(crate) fn name(&self, workspaces: &[Workspace]) -> String {
        match self {
            Self::Agents => "Your agents".to_owned(),
            Self::Workspace(id) => workspaces
                .iter()
                .find(|workspace| &workspace.id == id)
                .map_or_else(
                    || "Workspace".to_owned(),
                    |workspace| workspace.name.clone(),
                ),
        }
    }
}

/// One found skill and the plan's item for it.
pub(crate) struct Row<'a> {
    pub skill: FoundSkill<'a>,
    /// The item that imports it; none when no version can be imported, such as a blocked one.
    pub item: Option<&'a ImportItem>,
}

impl<'a> Row<'a> {
    pub(crate) fn key(&self) -> &'a str {
        self.skill.key
    }

    /// The version the row shows: the planned one, else the first.
    pub(crate) fn shown(&self) -> Option<&'a Candidate> {
        let planned = self.item.map(|item| &item.candidate_id);
        let versions = &self.skill.versions;
        versions
            .iter()
            .copied()
            .find(|version| Some(&version.id) == planned)
            .or_else(|| versions.first().copied())
    }

    pub(crate) fn tickable(&self) -> bool {
        self.item.is_some()
    }

    pub(crate) fn invalid(&self) -> bool {
        self.item
            .is_some_and(|item| item.validation == ValidationStatus::Invalid)
    }
}

pub(crate) struct Group<'a> {
    pub place: Place,
    pub rows: Vec<Row<'a>>,
}

/// Each found skill of `found` not in library with the plan's item for it, in scan order.
fn found_rows(found: &FoundImport) -> impl Iterator<Item = Row<'_>> {
    let listed: Vec<&Candidate> = found
        .scan
        .candidates
        .iter()
        .filter(|candidate| candidate.in_library().is_none())
        .collect();
    found_skills(&listed).into_iter().map(|skill| {
        let item = found.plan.items.iter().find(|item| {
            let planned = &item.candidate_id;
            skill.versions.iter().any(|version| &version.id == planned)
        });
        Row { skill, item }
    })
}

/// The rows of `found` offered for import, every one but the `ignored` keys, grouped by the place
/// of each skill's first location: Your agents first, then each workspace in sidebar order, each
/// in scan order.
pub(crate) fn groups<'a>(
    found: &'a FoundImport,
    workspaces: &[Workspace],
    ignored: &BTreeMap<String, String>,
) -> Vec<Group<'a>> {
    let mut groups: Vec<Group<'a>> = Vec::new();
    for row in found_rows(found).filter(|row| !ignored.contains_key(row.key())) {
        let place = place(&row.skill);
        match groups.iter_mut().find(|group| group.place == place) {
            Some(group) => group.rows.push(row),
            None => groups.push(Group {
                place,
                rows: vec![row],
            }),
        }
    }
    let position = |place: &Place| match place {
        Place::Agents => (0, 0),
        Place::Workspace(id) => (
            1,
            workspaces
                .iter()
                .find(|workspace| &workspace.id == id)
                .map_or(u32::MAX, |workspace| workspace.position),
        ),
    };
    groups.sort_by_key(|group| position(&group.place));
    groups
}

fn place(skill: &FoundSkill<'_>) -> Place {
    let first = skill
        .versions
        .first()
        .and_then(|version| version.locations.first());
    match first {
        Some(location) if location.global_agents.is_empty() => location
            .workspaces
            .first()
            .map_or(Place::Agents, |id| Place::Workspace(id.clone())),
        _ => Place::Agents,
    }
}

/// Every row of `groups`, in display order.
pub(crate) fn rows<'g, 'a>(groups: &'g [Group<'a>]) -> impl Iterator<Item = &'g Row<'a>> {
    groups.iter().flat_map(|group| &group.rows)
}

/// The ticks a fresh list starts with: every importable valid skill, up to 500, in display order.
pub(crate) fn default_ticks(groups: &[Group<'_>]) -> BTreeSet<String> {
    rows(groups)
        .filter(|row| row.tickable() && !row.invalid())
        .take(MAX_IMPORT)
        .map(|row| row.key().to_owned())
        .collect()
}

/// What Import takes: the ticked importable skills' planned versions, and whether one is invalid.
pub(crate) fn selection(groups: &[Group<'_>], ticked: &BTreeSet<String>) -> Selection {
    let chosen: Vec<&Row<'_>> = rows(groups)
        .filter(|row| ticked.contains(row.key()))
        .collect();
    Selection {
        ids: chosen
            .iter()
            .filter_map(|row| row.item.map(|item| item.candidate_id.clone()))
            .collect(),
        invalid: chosen.iter().any(|row| row.invalid()),
    }
}

pub(crate) struct Selection {
    pub ids: Vec<CandidateId>,
    pub invalid: bool,
}

impl Selection {
    pub(crate) fn over(&self) -> bool {
        self.ids.len() > MAX_IMPORT
    }
}

#[cfg(test)]
mod tests;
