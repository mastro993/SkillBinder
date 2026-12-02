//! Installing a plugin into another agent (P6, P11, A2, design T6): from the plugin's marketplace,
//! adding it first when the agent lacks it. `marketplace add` takes the marketplace's own
//! repository, as an agent that knows the marketplace records it, never the plugin's own
//! location; every row so far adds one with `<program> plugin marketplace add <repository>`. A
//! local plugin, or one whose marketplace no agent records a repository for, has no source to
//! install from.

use super::{Found, Marketplaces, Plugins, gone, row};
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
        let (key, step) = source(plugin, agent, &found.marketplaces)?;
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
            source: plugin.source.label().to_owned(),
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
        plugin.no_source = found
            .marketplaces
            .keys()
            .copied()
            .filter(|agent| plugin.install(*agent).is_none())
            .filter(|agent| source(plugin, *agent, &found.marketplaces).is_err())
            .collect();
    }
}

/// The name `agent`'s installer takes for `plugin`, `name@marketplace`, and the marketplace it
/// adds first when it lacks it.
fn source(
    plugin: &Plugin,
    agent: PluginAgent,
    marketplaces: &BTreeMap<PluginAgent, Marketplaces>,
) -> AppResult<(String, Option<MarketplaceStep>)> {
    let PluginSource::Marketplace {
        name: market,
        repository,
        ..
    } = &plugin.source
    else {
        return Err(no_source());
    };
    let key = format!("{}@{market}", plugin.name);
    if marketplaces
        .get(&agent)
        .is_some_and(|known| known.contains_key(market))
    {
        return Ok((key, None));
    }
    let repository = repository
        .clone()
        .or_else(|| {
            marketplaces
                .values()
                .find_map(|known| known.get(market).cloned().flatten())
        })
        .ok_or_else(no_source)?;
    let step = MarketplaceStep {
        name: market.clone(),
        repository,
    };
    Ok((key, Some(step)))
}

fn no_source() -> AppError {
    AppError::new(
        ErrorCategory::Validation,
        "No source to install from.",
        "Install it with the agent's own command.",
    )
}
