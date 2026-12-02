//! Installing a plugin into another agent (P6, P11, A2, design T6): from the plugin's marketplace,
//! adding it first when the agent lacks it. `marketplace add` takes the marketplace's own
//! repository, as an agent that knows the marketplace records it, never the plugin's own
//! location; every row so far adds one with `<program> plugin marketplace add <repository>`. Any
//! install's marketplace will do, one the agent knows first. A plugin from no marketplace, or only
//! from ones no agent records a repository for, has no source to install from; an agent whose
//! records couldn't be read is not offered Install, since what it knows is unknown.

use super::{Found, Market, Marketplaces, Plugins, gone, row};
use skillbinder_proto::*;
use std::collections::BTreeMap;

/// The commands an install runs, each as its program's arguments, in order.
pub(super) type Commands = Vec<Vec<String>>;

impl Plugins {
    /// What installing plugin `id` into `agent` does, which the user's consent names (P11).
    pub(crate) fn plan_install(
        &self,
        id: &PluginId,
        agent: PluginAgent,
    ) -> AppResult<PluginInstallPlan> {
        self.install(id, agent).map(|(plan, _)| plan)
    }

    /// The plan for installing plugin `id` into `agent`, and the commands it runs.
    pub(super) fn install(
        &self,
        id: &PluginId,
        agent: PluginAgent,
    ) -> AppResult<(PluginInstallPlan, Commands)> {
        let last = self.lock()?;
        let found = last.found.as_ref().ok_or_else(gone)?;
        let plugin = found
            .plugins
            .iter()
            .find(|p| &p.id == id)
            .ok_or_else(gone)?;
        let files = found.files.get(id).ok_or_else(gone)?;
        if plugin.install(agent).is_some() {
            return Err(AppError::new(
                ErrorCategory::Validation,
                format!("{} already has {}.", agent.name(), plugin.name),
                "Update or uninstall it there instead.",
            ));
        }
        let (market, step) = source(&files.markets, agent, &found.marketplaces)?;
        let key = format!("{}@{market}", plugin.name);
        let row = row(agent);
        let mut commands = Vec::new();
        if let Some(step) = &step {
            commands.push(
                ["plugin", "marketplace", "add", &step.repository]
                    .map(str::to_owned)
                    .into(),
            );
        }
        commands.push((row.arguments)(PluginAction::Install, &key).ok_or_else(|| {
            AppError::new(
                ErrorCategory::Validation,
                format!("{} can't install plugins from SkillBinder.", agent.name()),
                "Install it with the agent's own command.",
            )
        })?);
        let plan = PluginInstallPlan {
            source: market,
            skills: plugin.skills.len(),
            hooks: files.hooks,
            mcp_servers: files.mcp_servers,
            marketplace: step,
            commands: commands
                .iter()
                .map(|arguments| format!("{} {}", row.program, arguments.join(" ")))
                .collect(),
        };
        Ok((plan, commands))
    }
}

/// Marks each plugin's agents that lack it and can't install it (A2): only agents whose records
/// were read, since an unread agent's marketplaces are unknown.
pub(super) fn mark_no_source(found: &mut Found) {
    for plugin in &mut found.plugins {
        let markets = found
            .files
            .get(&plugin.id)
            .map_or(&[][..], |files| &files.markets);
        plugin.no_source = found
            .marketplaces
            .keys()
            .copied()
            .filter(|agent| plugin.install(*agent).is_none())
            .filter(|agent| source(markets, *agent, &found.marketplaces).is_err())
            .collect();
    }
}

/// The marketplace `agent` installs from, of those the plugin's installs came from: one it knows,
/// else one whose repository an agent records, which it adds first.
fn source(
    markets: &[Market],
    agent: PluginAgent,
    marketplaces: &BTreeMap<PluginAgent, Marketplaces>,
) -> AppResult<(String, Option<MarketplaceStep>)> {
    let known = marketplaces.get(&agent).ok_or_else(|| {
        AppError::new(
            ErrorCategory::Validation,
            format!("Couldn't read {}'s plugins.", agent.name()),
            "Check the agent's plugins with its own command. See logs for details.",
        )
    })?;
    if let Some((market, _)) = markets
        .iter()
        .find(|(market, _)| known.contains_key(market))
    {
        return Ok((market.clone(), None));
    }
    markets
        .iter()
        .find_map(|(market, repository)| {
            let repository = repository.clone().or_else(|| {
                marketplaces
                    .values()
                    .find_map(|known| known.get(market).cloned().flatten())
            })?;
            let step = MarketplaceStep {
                name: market.clone(),
                repository,
            };
            Some((market.clone(), Some(step)))
        })
        .ok_or_else(no_source)
}

fn no_source() -> AppError {
    AppError::new(
        ErrorCategory::Validation,
        "No source to install from.",
        "Install it with the agent's own command.",
    )
}
