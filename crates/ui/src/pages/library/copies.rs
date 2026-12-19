//! The rows of skill directories a library skill's copies go to: the Agents rows for your agents,
//! or a workspace's directory rows, and each directory as the user reads it. Universal stands for
//! the universal agents together, which share one directory.

use std::path::Path;

use crate::pages::agents::skills::{
    UNIVERSAL, agent_name, found_agents, split_universal, your_agents,
};
use skillbinder_proto::AgentOption;

/// Which Agents row a directory belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reader {
    /// The universal agents together, by display name.
    Universal(Vec<String>),
    /// One other agent, by registry id.
    Agent(String),
}

/// An Agents row and the global skill directory its agents read, or a workspace skill directory
/// and the agents that read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AgentRow {
    pub reader: Reader,
    /// The name the Agents section shows.
    pub name: String,
    /// Every agent that reads the directory, by name, the one whose logo the row shows first.
    pub names: Vec<String>,
    /// The registry identities of the row's agents.
    pub ids: Vec<String>,
    /// The skill directory as the app shows it.
    pub dir: String,
    /// The same directory with links resolved, as copies name it.
    pub resolved: String,
}

impl AgentRow {
    /// Whether the row's agents are yours: they share one global skill directory, so all or none.
    pub(crate) fn chosen(&self, agents: &[AgentOption]) -> bool {
        agents
            .iter()
            .any(|agent| agent.chosen && self.ids.contains(&agent.id))
    }
}

/// The Agents rows in section order: Universal first, then your other agents alphabetically.
pub(crate) fn agent_rows(agents: &[AgentOption], home: &str) -> Vec<AgentRow> {
    rows_of(your_agents(agents), home)
}

/// The rows Choose your agents offers, in the same order, for every agent found, chosen or not.
pub(crate) fn found_rows(agents: &[AgentOption], home: &str) -> Vec<AgentRow> {
    rows_of(found_agents(agents), home)
}

fn rows_of(agents: Vec<&AgentOption>, home: &str) -> Vec<AgentRow> {
    let (universal, others) = split_universal(agents, home);
    let directory = |agent: &AgentOption| {
        let dir = agent.global_skills_dir.clone()?;
        let resolved = agent
            .resolved_skills_dir
            .clone()
            .unwrap_or_else(|| dir.clone());
        Some((dir, resolved))
    };
    let mut rows = Vec::new();
    if let Some((dir, resolved)) = universal.first().and_then(|agent| directory(agent)) {
        rows.push(AgentRow {
            reader: Reader::Universal(universal.iter().map(|a| a.display_name.clone()).collect()),
            name: UNIVERSAL.to_owned(),
            names: universal.iter().map(|a| a.display_name.clone()).collect(),
            ids: universal.iter().map(|agent| agent.id.clone()).collect(),
            dir,
            resolved,
        });
    }
    rows.extend(others.into_iter().filter_map(|agent| {
        let (dir, resolved) = directory(agent)?;
        Some(AgentRow {
            reader: Reader::Agent(agent.id.clone()),
            name: agent_name(agent, home),
            names: vec![agent_name(agent, home)],
            ids: vec![agent.id.clone()],
            dir,
            resolved,
        })
    }));
    rows
}

/// A directory as the user reads it, with the home folder shortened to `~`.
pub(crate) fn shown_dir(dir: &str, home: &str) -> String {
    Path::new(dir)
        .strip_prefix(home)
        .map_or_else(|_| dir.to_owned(), |inner| format!("~/{}", inner.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use skillbinder_proto::SameSlug;

    fn agent(id: &str, name: &str, global: &str) -> AgentOption {
        AgentOption {
            id: id.to_owned(),
            display_name: name.to_owned(),
            workspace_skills_dir: ".agents/skills".to_owned(),
            other_workspace_dirs: Vec::new(),
            global_skills_dir: Some(global.to_owned()),
            resolved_skills_dir: Some(global.to_owned()),
            other_global_dirs: Vec::new(),
            same_slug: SameSlug::Unknown,
            detected: true,
            chosen: true,
            asked: true,
        }
    }

    #[test]
    fn rows_list_universal_first_and_only_your_agents() {
        let mut missing = agent("cursor", "Cursor", "/home/.cursor/skills");
        missing.chosen = false;
        let agents = [
            agent("amp", "Amp", "/home/.agents/skills"),
            agent("claude-code", "Claude Code", "/home/.claude/skills"),
            agent("codex", "Codex", "/home/.agents/skills"),
            missing,
        ];
        let found = found_rows(&agents, "/home");
        let names: Vec<_> = found.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(
            names,
            ["Universal", "Claude Code", "Cursor"],
            "the step offers Cursor"
        );
        let rows = agent_rows(&agents, "/home");
        let names: Vec<_> = rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["Universal", "Claude Code"]);
        assert_eq!(
            rows[0].reader,
            Reader::Universal(vec!["Amp".to_owned(), "Codex".to_owned()])
        );
        assert_eq!(rows[0].ids, ["amp", "codex"]);
    }

    #[test]
    fn a_directory_in_the_home_folder_reads_from_tilde() {
        assert_eq!(shown_dir("/home/.zed/skills", "/home"), "~/.zed/skills");
        assert_eq!(shown_dir("/opt/skills", "/home"), "/opt/skills");
    }
}
