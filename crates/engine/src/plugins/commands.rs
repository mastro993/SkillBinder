//! Plugin commands (design T6): Install runs the agent's own installer as its plan says, adding the
//! marketplace first when needed; Update and Uninstall run it on the plugin's name in that agent's
//! records. One command per agent at a time; SkillBinder writes nothing itself, and the next read
//! shows what the installer changed.

use super::{Plugins, row};
use crate::programs::Installers;
use skillbinder_proto::*;
use std::time::Duration;

/// How long an installer may take; an update can fetch the plugin again.
const TIMEOUT: Duration = Duration::from_secs(120);

impl Plugins {
    /// Runs `change` through its agent's installer, after the user's consent: Install's and
    /// Uninstall's confirmations in the app. An install runs only the plan the user confirmed,
    /// refusing when it has changed since, and stops at its first failing command.
    pub(crate) fn change(&self, installers: &Installers, change: &PluginChange) -> AppResult<()> {
        let row = row(change.agent);
        let commands = match change.action {
            PluginAction::Install => {
                let (plan, commands) = self.install(&change.plugin, change.agent)?;
                if change.confirmed.as_ref() != Some(&plan) {
                    return Err(AppError::new(
                        ErrorCategory::Stale,
                        "What this install runs has changed.",
                        "Click Install again to review it.",
                    ));
                }
                commands
            }
            action => {
                let key = self.key(&change.plugin, change.agent)?;
                let arguments = (row.arguments)(action, &key).ok_or_else(|| {
                    AppError::new(
                        ErrorCategory::Validation,
                        format!("{}'s installer can't do this.", change.agent.name()),
                        "Use the agent's own command.",
                    )
                })?;
                vec![arguments]
            }
        };
        let _busy = Busy::claim(self, change.agent)?;
        commands
            .iter()
            .try_for_each(|arguments| installers.run_tool(row.program, arguments, TIMEOUT))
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
