//! The engine's side of agents' plugins (ADR 0034, 0041): reading your plugin agents' plugins on
//! a thread of their own, since a plugin's skills are many small files, and their README and
//! SKILL.md for the plugin pages. Nothing is stored (ADR 0004).

use super::{Engine, action::Action, command_line::on_own_thread};
use crate::{agents::chosen_agents, places::Places};
use skillbinder_proto::*;
use std::collections::BTreeSet;

impl Engine {
    /// Reads your plugin agents' plugins again; [`Self::current_plugins`] shows them once read.
    pub async fn read_plugins(&self) -> AppResult<()> {
        self.action(Action::ReadPlugins, Vec::new(), |engine| async move {
            let (places, chosen, log) = engine
                .call(|state| {
                    let chosen: BTreeSet<String> = chosen_agents(&state.agents()?)
                        .map(|agent| agent.id.clone())
                        .collect();
                    let places = Places {
                        home: state.config.home.clone(),
                        environment: state.config.environment.clone(),
                    };
                    Ok((places, chosen, state.log.clone()))
                })
                .await?;
            let plugins = engine.owner.plugins.clone();
            on_own_thread("skillbinder-plugins", move || {
                plugins.refresh(&places, &chosen, &log)
            })
            .await
        })
        .await
    }

    /// The last read's plugins, without waiting on the worker.
    pub fn current_plugins(&self) -> AppResult<PluginsSnapshot> {
        self.owner.plugins.current()
    }

    /// Plugin `id`'s README, from the folder the last read found it in.
    pub async fn preview_plugin(&self, id: PluginId) -> AppResult<PluginFile> {
        let plugins = self.owner.plugins.clone();
        let subject = vec![("plugin", id.to_string())];
        self.action(Action::PreviewPlugin, subject, |_| {
            on_own_thread("skillbinder-plugins", move || plugins.readme(&id))
        })
        .await
    }

    /// The SKILL.md of plugin `id`'s skill `slug`.
    pub async fn preview_plugin_skill(&self, id: PluginId, slug: String) -> AppResult<PluginFile> {
        let plugins = self.owner.plugins.clone();
        let subject = vec![("plugin", id.to_string()), ("slug", slug.clone())];
        self.action(Action::PreviewPlugin, subject, |_| {
            on_own_thread("skillbinder-plugins", move || plugins.skill_md(&id, &slug))
        })
        .await
    }
}
