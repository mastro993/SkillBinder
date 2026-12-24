//! A place that holds skills and has a page of its own: a workspace, or one global skill
//! directory your agents read. The pages, the Add skill picker, and removals all name one, and
//! [`Resolved`] says what it is in a snapshot.

use crate::pages::library::copies::{AgentRow, Reader, agent_rows, shown_dir};
use crate::pages::library::targets::sharing;
use crate::pages::workspace::targets::folders;
use crate::snapshot_query::{Entry, agent_skills, workspace_skills};
use skillbinder_proto::{AppSnapshot, CandidateLocation, PresetId, Skill, Workspace, WorkspaceId};

/// Where a skill can be added, removed, or found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Workspace(WorkspaceId),
    /// One of your agents' global skill directory, by registry identity.
    Agent(String),
    /// The universal agents' shared global skill directory.
    Universal,
}

/// A place in a snapshot.
#[derive(Debug)]
pub(crate) enum Resolved<'a> {
    Workspace(&'a Workspace),
    /// The Agents row of one of your agents, or Universal's, and the id of each of your agents
    /// reading its directory.
    Agents {
        row: AgentRow,
        ids: Vec<String>,
    },
}

impl<'a> Resolved<'a> {
    /// `place` in `snapshot`, or `None` once it is gone.
    pub(crate) fn of(snapshot: &'a AppSnapshot, place: &Place) -> Option<Self> {
        if let Place::Workspace(id) = place {
            let workspace = snapshot.workspaces.iter().find(|w| &w.id == id)?;
            return Some(Self::Workspace(workspace));
        }
        let rows = agent_rows(&snapshot.agents, &snapshot.home);
        let row = rows.iter().find(|row| match (place, &row.reader) {
            (Place::Universal, Reader::Universal(_)) => true,
            (Place::Agent(id), _) => row.ids.contains(id),
            _ => false,
        })?;
        let ids = sharing(row, &rows);
        let row = row.clone();
        Some(Self::Agents { row, ids })
    }

    /// Its name, as the sidebar shows it.
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Workspace(workspace) => &workspace.name,
            Self::Agents { row, .. } => &row.name,
        }
    }

    /// Its directory, as the user reads it.
    pub(crate) fn path(&self, home: &str) -> String {
        match self {
            Self::Workspace(workspace) => shown_dir(&workspace.path, home),
            Self::Agents { row, .. } => shown_dir(&row.dir, home),
        }
    }

    /// Whether it is a workspace whose folder is missing, which takes no change.
    pub(crate) fn missing(&self) -> bool {
        match self {
            Self::Workspace(workspace) => workspace.missing,
            Self::Agents { .. } => false,
        }
    }

    /// The folders it holds skills in: a workspace's, or your agents' one directory.
    pub(crate) fn folders(&self, snapshot: &AppSnapshot) -> Vec<Entry> {
        match self {
            Self::Workspace(workspace) => folders(&snapshot.agents, workspace, &snapshot.home),
            Self::Agents { row, ids } => Entry::grouped([(row.clone(), ids.clone())]),
        }
    }

    /// The library skills it holds, by name: a workspace's own, or those the `active` preset
    /// holds for the agents reading the directory, and none without one.
    pub(crate) fn skills(
        &self,
        snapshot: &'a AppSnapshot,
        active: Option<&PresetId>,
    ) -> Vec<&'a Skill> {
        match (self, active) {
            (Self::Workspace(workspace), _) => workspace_skills(snapshot, workspace),
            (Self::Agents { ids, .. }, Some(active)) => agent_skills(snapshot, active, ids),
            (Self::Agents { .. }, None) => Vec::new(),
        }
    }

    /// Whether the scan found `location` here: in any skill directory it walks in a workspace's
    /// folder, or in your agents' own global skill directory.
    pub(crate) fn found(&self, location: &CandidateLocation) -> bool {
        match self {
            Self::Workspace(workspace) => location.workspaces.contains(&workspace.id),
            Self::Agents { ids, .. } => {
                let agents = &location.global_agents;
                agents.iter().any(|agent| ids.contains(agent))
            }
        }
    }
}
