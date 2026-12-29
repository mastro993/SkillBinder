//! What a plugin page's agent rows run and show (design T6, A3, A5, A9): each agent's running
//! command, one at a time per agent, which outlasts the page; the open page's failed rows, with
//! the installer's last error line, until the row's next command or the page is left; and the
//! open page's plugin as last listed, which stays, Not installed everywhere, after its last
//! Uninstall until the page is left.

use crate::state::Route;
use skillbinder_proto::{
    AppError, AppSnapshot, Plugin, PluginAction, PluginAgent, PluginId, PluginSource,
};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Rows {
    running: BTreeMap<PluginAgent, (PluginId, PluginAction)>,
    errors: BTreeMap<(PluginId, PluginAgent), String>,
    kept: Option<Plugin>,
}

impl Rows {
    /// What `agent` runs on `plugin`, if anything.
    pub(crate) fn running(&self, plugin: &PluginId, agent: PluginAgent) -> Option<PluginAction> {
        let running = self.running.get(&agent);
        running
            .filter(|(id, _)| id == plugin)
            .map(|(_, action)| *action)
    }

    /// Whether `agent` runs a command on any plugin, so its buttons wait.
    pub(crate) fn busy(&self, agent: PluginAgent) -> bool {
        self.running.contains_key(&agent)
    }

    /// The error under `agent`'s row on `plugin`'s page.
    pub(crate) fn error(&self, plugin: &PluginId, agent: PluginAgent) -> Option<&str> {
        self.errors
            .get(&(plugin.clone(), agent))
            .map(String::as_str)
    }

    /// The kept plugin `id`.
    pub(crate) fn kept(&self, id: &PluginId) -> Option<&Plugin> {
        self.kept.as_ref().filter(|plugin| &plugin.id == id)
    }

    /// Starts `action` on `plugin` in `agent`, clearing its row's error, unless the agent runs
    /// another command; returns whether it started.
    pub(super) fn start(
        &mut self,
        plugin: &PluginId,
        agent: PluginAgent,
        action: PluginAction,
    ) -> bool {
        if self.busy(agent) {
            return false;
        }
        self.clear_error(plugin, agent);
        self.running.insert(agent, (plugin.clone(), action));
        true
    }

    /// `agent`'s command ended.
    pub(super) fn finish(&mut self, agent: PluginAgent) {
        self.running.remove(&agent);
    }

    /// Clears the error under `agent`'s row on `plugin`'s page, as its next command starts.
    pub(super) fn clear_error(&mut self, plugin: &PluginId, agent: PluginAgent) {
        self.errors.remove(&(plugin.clone(), agent));
    }

    /// Shows `error` under `agent`'s row while `route` is still `plugin`'s page; a page left
    /// meanwhile drops it.
    pub(super) fn fail(
        &mut self,
        route: &Route,
        plugin: PluginId,
        agent: PluginAgent,
        error: AppError,
    ) {
        if matches!(route, Route::Plugin(id) if id == &plugin) {
            self.errors.insert((plugin, agent), error.message);
        }
    }

    /// The window opened `route`: a plugin's page keeps its plugin as `snapshot` lists it.
    pub(super) fn open(&mut self, route: &Route, snapshot: &AppSnapshot) {
        self.kept = match route {
            Route::Plugin(id) => snapshot.plugins.plugin(id).cloned(),
            _ => None,
        };
    }

    /// The window left the page: its errors and its kept plugin go.
    pub(super) fn leave(&mut self) {
        self.errors.clear();
        self.kept = None;
    }

    /// Follows the open page's plugin into `latest`; true while it stays though `latest` no
    /// longer lists it, installed nowhere (A9). A plugin missing because an agent that had it
    /// couldn't be read is not uninstalled, so its page falls back to the tab that says why.
    pub(super) fn hold(&mut self, route: &Route, latest: &AppSnapshot) -> bool {
        let Route::Plugin(id) = route else {
            return false;
        };
        if let Some(plugin) = latest.plugins.plugin(id) {
            self.kept = Some(plugin.clone());
            return false;
        }
        match &mut self.kept {
            Some(kept) if &kept.id == id && !unread(kept, latest) => {
                kept.installs.clear();
                true
            }
            _ => false,
        }
    }
}

/// Whether an agent that had `plugin` couldn't be read by `latest`'s read.
fn unread(plugin: &Plugin, latest: &AppSnapshot) -> bool {
    let mut errors = latest.plugins.errors.iter();
    errors.any(|(agent, _)| plugin.install(*agent).is_some())
}

/// `route` on the plugin `latest` lists in place of `old`, the one it showed, when `old`'s id
/// changed because the only install recording where it lives came or went (A5): the plugin of the
/// same name from the same marketplace. `None` while `latest` still lists `old`'s id, or when an
/// agent that had it couldn't be read, whose page falls back to the tab that says why.
pub(super) fn renamed(route: &Route, old: Option<&Plugin>, latest: &AppSnapshot) -> Option<Route> {
    let old = old?;
    if unread(old, latest) || latest.plugins.plugin(&old.id).is_some() {
        return None;
    }
    let PluginSource::Marketplace { name: market, .. } = &old.source else {
        return None;
    };
    let same = |plugin: &&Plugin| {
        let source = &plugin.source;
        plugin.name == old.name
            && matches!(source, PluginSource::Marketplace { name, .. } if name == market)
    };
    let new = latest.plugins.plugins.iter().find(same)?;
    match route {
        Route::Plugin(id) if id == &old.id => Some(Route::Plugin(new.id.clone())),
        Route::PluginSkill(id, slug) if id == &old.id => {
            Some(Route::PluginSkill(new.id.clone(), slug.clone()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
