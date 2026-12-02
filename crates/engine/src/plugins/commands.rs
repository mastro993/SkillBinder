//! Plugin commands (design T6): Install runs the agent's own installer as its plan says, adding the
//! marketplace first when needed; Update and Uninstall run it on the plugin's name in that agent's
//! records. One command per agent at a time; SkillBinder writes nothing itself, and the next read
//! shows what the installer changed. An installer that exits 0 when it fails has its outcome read
//! back from the agent's records.

use super::{Installed, Plugins, gone, row};
use crate::{logging::Logger, programs::Installers};
use skillbinder_proto::*;
use std::time::Duration;

/// How long an installer may take; an update can fetch the plugin again.
const TIMEOUT: Duration = Duration::from_secs(120);

impl Plugins {
    /// Runs `change` through its agent's installer, after the user's consent: Install's and
    /// Uninstall's confirmations in the app. An install runs only the plan the user confirmed,
    /// refusing when it has changed since, and stops at its first failing command. An installer
    /// that exits 0 when it fails succeeds only once the agent's records show the change.
    pub(crate) fn change(
        &self,
        installers: &Installers,
        change: &PluginChange,
        log: &Logger,
    ) -> AppResult<()> {
        let row = row(change.agent);
        let name = self.name(&change.plugin)?;
        let (commands, key) = match change.action {
            PluginAction::Install => {
                let (plan, commands) = self.install(&change.plugin, change.agent)?;
                if change.confirmed.as_ref() != Some(&plan) {
                    return Err(AppError::new(
                        ErrorCategory::Stale,
                        "What this install runs has changed.",
                        "Click Install again to review it.",
                    ));
                }
                (commands, None)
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
                (vec![arguments], Some(key))
            }
        };
        let _busy = Busy::claim(self, change.agent)?;
        // The install the command changes: by its key, or by the plugin's name for an install.
        let target = |installed: &Installed| match &key {
            Some(key) => &installed.key == key,
            None => installed.name == name,
        };
        let unreported = unreported(change.agent, change.action);
        let before = if unreported {
            recorded(installers, change.agent, log, &target)?
        } else {
            None
        };
        let mut said = String::new();
        for arguments in &commands {
            said = installers.run_tool(row.program, arguments, TIMEOUT)?;
        }
        if !unreported {
            return Ok(());
        }
        let after = recorded(installers, change.agent, log, &target)?;
        let done = match change.action {
            PluginAction::Install => after.is_some(),
            PluginAction::Update => after.is_some() && after != before,
            PluginAction::Uninstall => after.is_none(),
        };
        if done {
            Ok(())
        } else {
            Err(not_done(change, &name, &said))
        }
    }

    /// Plugin `id`'s name, as the last read found it.
    fn name(&self, id: &PluginId) -> AppResult<String> {
        self.lock()?
            .found
            .as_ref()
            .and_then(|found| found.plugins.iter().find(|plugin| &plugin.id == id))
            .map(|plugin| plugin.name.clone())
            .ok_or_else(gone)
    }
}

/// Whether `agent`'s installer exits 0 when `action` fails: Qwen Code 0.29.2's `extensions
/// update`, which says the extension is up to date when it couldn't check its source, and every
/// command of CodeBuddy Code 2.188.1.
fn unreported(agent: PluginAgent, action: PluginAction) -> bool {
    matches!(
        (agent, action),
        (PluginAgent::QwenCode, PluginAction::Update) | (PluginAgent::CodeBuddy, _)
    )
}

/// The version of `agent`'s install that `target` picks, read from its records now: `None`
/// without one, and `Some(None)` for one with no version.
fn recorded(
    installers: &Installers,
    agent: PluginAgent,
    log: &Logger,
    target: &dyn Fn(&Installed) -> bool,
) -> AppResult<Option<Option<String>>> {
    let records = (row(agent).read)(&installers.places, log)?;
    Ok(records
        .installed
        .into_iter()
        .find(|installed| target(installed))
        .map(|installed| installed.install.version))
}

/// A command that exited 0 though the agent's records don't show it done: what CodeBuddy said
/// on its error output, where it says why; Qwen Code's holds only Node's warnings.
fn not_done(change: &PluginChange, name: &str, said: &str) -> AppError {
    let verb = match change.action {
        PluginAction::Install => "install",
        PluginAction::Update => "update",
        PluginAction::Uninstall => "uninstall",
    };
    let reason = match change.agent {
        PluginAgent::CodeBuddy => said.lines().last().map(str::trim),
        _ => None,
    };
    let message = match reason {
        Some(line) if !line.is_empty() => line.to_owned(),
        _ => format!("{} didn't {verb} {name}.", change.agent.name()),
    };
    AppError::new(
        ErrorCategory::Storage,
        message,
        "Try again. See logs for details.",
    )
    .because(format_args!(
        "{} exited 0, but its records don't show the {verb}: {said}",
        row(change.agent).program
    ))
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
