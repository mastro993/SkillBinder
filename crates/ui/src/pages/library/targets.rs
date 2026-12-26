//! Which agents the active preset holds a library skill for, and the targets after choosing a
//! pill. Agents reading one directory are one pill, since the directory holds the copy.

use super::copies::AgentRow;
use skillbinder_proto::Targets;
use std::collections::BTreeSet;

/// Whether `targets` hold the skill for any of `ids`.
pub(crate) fn held(targets: Option<&Targets>, ids: &[String]) -> bool {
    targets.is_some_and(|targets| ids.iter().any(|id| targets.includes(id)))
}

/// The id of every agent reading `row`'s directory: its own, and those of the other `rows`
/// whose directory is a link to it or that it links to.
pub(crate) fn sharing(row: &AgentRow, rows: &[AgentRow]) -> Vec<String> {
    rows.iter()
        .filter(|other| other.resolved == row.resolved)
        .flat_map(|other| other.ids.iter().cloned())
        .collect()
}

/// The targets after choosing a pill reading for `ids`: they leave when the skill is held for
/// them and join otherwise. Leaving all agents keeps every other one of your agents as a specific
/// list, which never gains agents; `every` lists your agents.
pub(crate) fn toggled(targets: Option<&Targets>, ids: &[String], every: &[String]) -> Targets {
    let mut agents: BTreeSet<String> = match targets {
        None => BTreeSet::new(),
        Some(Targets::AllAgents) => every.iter().cloned().collect(),
        Some(Targets::Agents(agents)) => agents.clone(),
    };
    if held(targets, ids) {
        for id in ids {
            agents.remove(id);
        }
    } else {
        agents.extend(ids.iter().cloned());
    }
    Targets::Agents(agents)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agents(ids: &[&str]) -> Targets {
        Targets::Agents(ids.iter().map(|id| (*id).to_owned()).collect())
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn choosing_a_pill_toggles_its_agents_into_a_specific_list() {
        let (universal, claude) = (ids(&["amp", "codex"]), ids(&["claude-code"]));
        let every = ids(&["amp", "codex", "claude-code"]);
        let all = Some(&Targets::AllAgents);
        assert_eq!(toggled(all, &universal, &every), agents(&["claude-code"]));
        assert_eq!(toggled(None, &claude, &every), agents(&["claude-code"]));
        let only_claude = agents(&["claude-code"]);
        assert_eq!(
            toggled(Some(&only_claude), &universal, &every),
            agents(&["amp", "claude-code", "codex"]),
            "a specific list stays specific even once it names every agent"
        );
        assert_eq!(toggled(Some(&only_claude), &claude, &every), agents(&[]));
    }
}
