//! Installing a plugin into another agent (P6, P9, P11, A2, design T6): from where its installer
//! takes it ([`install_from`]). A marketplace install adds the marketplace first when the agent
//! lacks it; `marketplace add` takes the marketplace's own repository, as an agent that knows the
//! marketplace records it, never the plugin's own location, and every marketplace row adds one
//! with `<program> plugin marketplace add <repository>` but Qwen Code's, which installs
//! `<owner/repo>:<p>` straight from the marketplace's GitHub repository.

use super::install_from::{InstallFrom, Source, cant_use, install_from};
use super::{Found, Plugins, gone, row};
use skillbinder_proto::*;

/// The commands an install runs, each as its program's arguments, in order.
pub(super) type Commands = Vec<Vec<String>>;

impl Plugins {
    /// What installing plugin `id` into `agent` does, which the user's consent names (P11).
    pub(crate) fn plan_install(
        &self,
        id: &PluginId,
        agent: PluginAgent,
    ) -> AppResult<PluginInstallPlan> {
        self.install(id, agent).map(|(plan, ..)| plan)
    }

    /// The plan for installing plugin `id` into `agent`, the commands it runs, and the name its
    /// installer takes for the plugin.
    pub(super) fn install(
        &self,
        id: &PluginId,
        agent: PluginAgent,
    ) -> AppResult<(PluginInstallPlan, Commands, String)> {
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
        let source = match install_from(files, agent, &found.marketplaces)? {
            InstallFrom::Source(source) => source,
            InstallFrom::CantUse => return Err(cant_use(agent)),
        };
        let row = row(agent);
        let key = source.key(&plugin.name, row.takes);
        let mut commands = Vec::new();
        let step = match &source {
            Source::Marketplace { step, .. } => step.clone(),
            Source::Repository(_) | Source::Npm(_) => None,
        };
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
            source: source.label().to_owned(),
            skills: plugin.skills.len(),
            hooks: files.hooks,
            mcp_servers: files.mcp_servers,
            marketplace: step,
            commands: commands
                .iter()
                .map(|arguments| format!("{} {}", row.program, arguments.join(" ")))
                .collect(),
        };
        Ok((plan, commands, key))
    }
}

/// Marks each plugin's agents that lack it and can't install it: those with no source (A2) and
/// those that can't use it (P9). Only agents whose records were read, since an unread agent's
/// marketplaces are unknown.
pub(super) fn mark_unavailable(found: &mut Found) {
    for plugin in &mut found.plugins {
        let Some(files) = found.files.get(&plugin.id) else {
            continue;
        };
        for agent in found.marketplaces.keys().copied() {
            if plugin.install(agent).is_some() {
                continue;
            }
            match install_from(files, agent, &found.marketplaces) {
                Ok(InstallFrom::Source(_)) => {}
                Ok(InstallFrom::CantUse) => plugin.cant_use.push(agent),
                Err(_) => plugin.no_source.push(agent),
            }
        }
    }
}
