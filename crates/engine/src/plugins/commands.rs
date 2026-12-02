//! Plugin commands (design T6): Update and Uninstall run the agent's own installer on the
//! plugin's name in that agent's records, one command per agent at a time. SkillBinder writes
//! nothing itself; the next read shows what the installer changed.

use super::{Plugins, row};
use crate::programs::Installers;
use skillbinder_proto::*;
use std::time::Duration;

/// How long an installer may take; an update can fetch the plugin again.
const TIMEOUT: Duration = Duration::from_secs(120);

impl Plugins {
    /// Runs `change` through its agent's installer, after the user's consent: Uninstall's
    /// confirmation in the app.
    pub(crate) fn change(&self, installers: &Installers, change: &PluginChange) -> AppResult<()> {
        let key = self.key(&change.plugin, change.agent)?;
        let row = row(change.agent);
        let _busy = Busy::claim(self, change.agent)?;
        installers.run_tool(row.program, &(row.arguments)(change.action, &key), TIMEOUT)
    }
}

/// An agent running a plugin command, until dropped.
struct Busy<'a> {
    plugins: &'a Plugins,
    agent: PluginAgent,
}

impl<'a> Busy<'a> {
    /// Marks `agent` busy, or refuses while another of its commands runs.
    fn claim(plugins: &'a Plugins, agent: PluginAgent) -> AppResult<Self> {
        if !plugins.lock()?.busy.insert(agent) {
            return Err(AppError::new(
                ErrorCategory::Busy,
                format!("{} is still changing a plugin.", agent.name()),
                "Try again once it finishes.",
            ));
        }
        Ok(Self { plugins, agent })
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        if let Ok(mut last) = self.plugins.lock() {
            last.busy.remove(&self.agent);
        }
    }
}
