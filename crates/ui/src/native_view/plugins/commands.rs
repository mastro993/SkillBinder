//! Install, Update, and Uninstall on a plugin page's agent rows (design T6, A1, A3, A9); Install's
//! consent is in `install.rs`. A command runs
//! through the agent's own installer: its row's button turns while it runs and that agent's other
//! buttons wait, while other agents' rows stay usable; a failure shows the installer's last error
//! line under the row until the row's next command or the page is left. A plugin uninstalled
//! from its last agent stays on its page, Not installed everywhere, until the page is left.

use super::super::route::Route;
use super::super::{DialogState, NativeView};
use gpui_kit::component::dialog::Dialog;
use gpui_kit::{Context, SharedString};
use skillbinder_design::{Button, DialogFooter, DialogHeader, DialogSize};
use skillbinder_proto::{
    AppError, AppSnapshot, Plugin, PluginAction, PluginAgent, PluginChange, PluginId, PluginSource,
};
use std::collections::BTreeMap;

/// The plugin commands that run, and what the open plugin page keeps.
#[derive(Default)]
pub(in crate::native_view) struct PluginRows {
    /// Each agent's running command, on which plugin: one at a time per agent.
    running: BTreeMap<PluginAgent, (PluginId, PluginAction)>,
    /// The open page's failed rows, with the installer's last error line.
    errors: BTreeMap<(PluginId, PluginAgent), SharedString>,
    /// The open page's plugin as last listed, which outlasts its last install (A9).
    kept: Option<Plugin>,
}

impl PluginRows {
    /// What `agent` runs on `plugin`, if anything.
    pub(super) fn running(&self, plugin: &PluginId, agent: PluginAgent) -> Option<PluginAction> {
        self.running
            .get(&agent)
            .filter(|(id, _)| id == plugin)
            .map(|(_, action)| *action)
    }

    /// Whether `agent` runs a command on any plugin, so its buttons wait.
    pub(super) fn busy(&self, agent: PluginAgent) -> bool {
        self.running.contains_key(&agent)
    }

    /// The error under `agent`'s row on `plugin`'s page.
    pub(super) fn error(&self, plugin: &PluginId, agent: PluginAgent) -> Option<&SharedString> {
        self.errors.get(&(plugin.clone(), agent))
    }

    /// The kept plugin `id`, once no read lists it.
    pub(super) fn kept(&self, id: &PluginId) -> Option<&Plugin> {
        self.kept.as_ref().filter(|plugin| &plugin.id == id)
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
            self.errors.insert((plugin, agent), error.message.into());
        }
    }

    /// Opens `route`: a plugin page keeps its plugin as `snapshot` lists it.
    pub(in crate::native_view) fn open(&mut self, route: &Route, snapshot: &AppSnapshot) {
        self.errors.clear();
        self.kept = match route {
            Route::Plugin(id) => snapshot.plugins.plugin(id).cloned(),
            _ => None,
        };
    }

    /// Follows the open page's plugin into `latest`; true while it stays though `latest` no
    /// longer lists it, installed nowhere (A9). A plugin missing because an agent that had it
    /// couldn't be read is not uninstalled, so its page falls back to the tab that says why.
    pub(in crate::native_view) fn hold(&mut self, route: &Route, latest: &AppSnapshot) -> bool {
        let Route::Plugin(id) = route else {
            return false;
        };
        if let Some(plugin) = latest.plugins.plugin(id) {
            self.kept = Some(plugin.clone());
            return false;
        }
        let unread = |kept: &Plugin| {
            latest
                .plugins
                .errors
                .iter()
                .any(|(agent, _)| kept.install(*agent).is_some())
        };
        match &mut self.kept {
            Some(kept) if &kept.id == id && !unread(kept) => {
                kept.installs.clear();
                true
            }
            _ => false,
        }
    }
}

/// `route` on the plugin `latest` lists in place of `old`, the one it showed, when `old`'s id
/// changed because the only install recording where it lives came or went (A5): the plugin of the
/// same name from the same marketplace. `None` while `latest` still lists `old`'s id, or when an
/// agent that had it couldn't be read, whose page falls back to the tab that says why.
pub(in crate::native_view) fn renamed(
    route: &Route,
    old: Option<&Plugin>,
    latest: &AppSnapshot,
) -> Option<Route> {
    let old = old?;
    let unread = latest
        .plugins
        .errors
        .iter()
        .any(|(agent, _)| old.install(*agent).is_some());
    if unread || latest.plugins.plugin(&old.id).is_some() {
        return None;
    }
    let PluginSource::Marketplace { name: market, .. } = &old.source else {
        return None;
    };
    let new = latest.plugins.plugins.iter().find(|plugin| {
        plugin.name == old.name
            && matches!(&plugin.source, PluginSource::Marketplace { name, .. } if name == market)
    })?;
    match route {
        Route::Plugin(id) if id == &old.id => Some(Route::Plugin(new.id.clone())),
        Route::PluginSkill(id, slug) if id == &old.id => {
            Some(Route::PluginSkill(new.id.clone(), slug.clone()))
        }
        _ => None,
    }
}

impl NativeView {
    /// Runs `change` unless its agent runs another command, clearing its row's error first.
    pub(super) fn change_plugin(&mut self, change: PluginChange, cx: &mut Context<Self>) {
        let rows = &mut self.plugin_rows;
        if rows.busy(change.agent) {
            return;
        }
        rows.clear_error(&change.plugin, change.agent);
        rows.running
            .insert(change.agent, (change.plugin.clone(), change.action));
        let (plugin, agent) = (change.plugin.clone(), change.agent);
        let client = self.client.clone();
        self.ask(
            async move { client.change_plugin(change).await },
            move |view, changed, cx| {
                view.plugin_rows.running.remove(&agent);
                if let Err(error) = changed {
                    view.plugin_rows.fail(&view.route, plugin, agent, error);
                }
                cx.notify();
            },
            cx,
        );
    }

    /// A1's confirmation, "Uninstall fstack from Claude Code?", with Uninstall as a danger
    /// button; there is no Undo.
    pub(in crate::native_view) fn uninstall_plugin_dialog(
        &self,
        dialog: Dialog,
        plugin: &PluginId,
        agent: PluginAgent,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let name = self
            .plugin(plugin)
            .map_or_else(|| plugin.to_string(), |plugin| plugin.name.clone());
        let change = PluginChange {
            plugin: plugin.clone(),
            agent,
            action: PluginAction::Uninstall,
            confirmed: None,
        };
        let uninstall = Button::new("uninstall-plugin-confirm")
            .label("Uninstall")
            .danger()
            .on_click(cx.listener(move |view, _, _, cx| {
                view.dialog = DialogState::None;
                view.change_plugin(change.clone(), cx);
            }));
        let footer = DialogFooter::new()
            .secondary(self.dialog_cancel("uninstall-plugin-cancel", cx))
            .primary(uninstall);
        self.dialog_frame(
            DialogSize::Compact,
            DialogHeader::new(format!("Uninstall {name} from {}?", agent.name())),
            cx,
        )
        .footer(footer)
        .apply(dialog, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::snapshot_query::fixture::Fixture;
    use super::*;
    use skillbinder_proto::PluginInstall;

    fn fstack() -> Plugin {
        Plugin {
            id: PluginId("fstack@github.com/mastro993/fstack".into()),
            name: "fstack".into(),
            description: String::new(),
            source: PluginSource::Local,
            skills: Vec::new(),
            installs: vec![PluginInstall {
                agent: PluginAgent::ClaudeCode,
                version: Some("0.9.0".into()),
                off: false,
            }],
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: Vec::new(),
        }
    }

    fn snapshot(plugins: Vec<Plugin>) -> AppSnapshot {
        let mut snapshot = Fixture::new().build();
        snapshot.plugins.plugins = plugins;
        snapshot.plugins.reading = false;
        snapshot
    }

    #[test]
    fn a_plugin_uninstalled_from_its_last_agent_stays_until_the_page_is_left() {
        let plugin = fstack();
        let route = Route::Plugin(plugin.id.clone());
        let mut rows = PluginRows::default();
        rows.open(&route, &snapshot(vec![plugin.clone()]));
        assert!(!rows.hold(&route, &snapshot(vec![plugin.clone()])));
        assert!(rows.hold(&route, &snapshot(Vec::new())));
        let Some(kept) = rows.kept(&plugin.id) else {
            panic!("the page keeps its plugin")
        };
        assert_eq!(kept.name, "fstack");
        assert!(kept.installs.is_empty(), "Not installed everywhere");
        // Leaving the page drops it, so the next read falls back.
        rows.open(&Route::Library, &snapshot(Vec::new()));
        assert!(rows.kept(&plugin.id).is_none());
        assert!(!rows.hold(&route, &snapshot(Vec::new())));
    }

    #[test]
    fn a_failure_shows_under_its_row_only_while_its_page_is_open_until_the_next_command() {
        let plugin = fstack().id;
        let agent = PluginAgent::GitHubCopilot;
        let mut rows = PluginRows::default();
        let failed = || AppError::validation("copilot not found.");
        rows.fail(&Route::Library, plugin.clone(), agent, failed());
        assert!(rows.error(&plugin, agent).is_none(), "a page left drops it");
        rows.fail(
            &Route::Plugin(plugin.clone()),
            plugin.clone(),
            agent,
            failed(),
        );
        assert_eq!(
            rows.error(&plugin, agent).map(|error| error.as_ref()),
            Some("copilot not found.")
        );
        assert!(rows.error(&plugin, PluginAgent::ClaudeCode).is_none());
        rows.clear_error(&plugin, agent);
        assert!(rows.error(&plugin, agent).is_none());
    }

    /// `fstack` from `fedemas` under `id`, installed in `agents`.
    fn from_fedemas(id: &str, agents: &[PluginAgent]) -> Plugin {
        Plugin {
            id: PluginId(id.into()),
            source: PluginSource::Marketplace {
                name: "fedemas".into(),
                repository: Some("mastro993/fstack".into()),
                plugin: None,
            },
            installs: agents
                .iter()
                .map(|agent| PluginInstall {
                    agent: *agent,
                    version: Some("0.9.0".into()),
                    off: false,
                })
                .collect(),
            ..fstack()
        }
    }

    #[test]
    fn a_page_follows_its_plugin_when_the_install_recording_its_location_comes_or_goes() {
        use PluginAgent::{ClaudeCode, GitHubCopilot};
        let located = from_fedemas(
            "fstack@github.com/mastro993/fstack",
            &[ClaudeCode, GitHubCopilot],
        );
        let by_market = from_fedemas("fstack@fedemas", &[GitHubCopilot]);
        // Uninstalled from Claude Code, whose install alone records where fstack lives.
        let route = Route::Plugin(located.id.clone());
        let after = snapshot(vec![by_market.clone()]);
        assert_eq!(
            renamed(&route, Some(&located), &after),
            Some(Route::Plugin(by_market.id.clone()))
        );
        // Installed into Claude Code from Copilot alone, so a location now names it.
        let skill = Route::PluginSkill(by_market.id.clone(), "tdd".into());
        assert_eq!(
            renamed(&skill, Some(&by_market), &snapshot(vec![located.clone()])),
            Some(Route::PluginSkill(located.id.clone(), "tdd".into()))
        );
        // Still listed, or gone everywhere: nothing to follow.
        assert_eq!(
            renamed(&route, Some(&located), &snapshot(vec![located.clone()])),
            None
        );
        assert_eq!(renamed(&route, Some(&located), &snapshot(Vec::new())), None);
        // Missing because Claude Code couldn't be read: the tab says why instead.
        let mut unread = snapshot(vec![by_market.clone()]);
        unread
            .plugins
            .errors
            .push((ClaudeCode, AppError::storage()));
        assert_eq!(renamed(&route, Some(&located), &unread), None);
        // A plugin of that name from another marketplace is another plugin.
        let mut other = by_market;
        other.source = PluginSource::Local;
        assert_eq!(
            renamed(&route, Some(&located), &snapshot(vec![other])),
            None
        );
    }

    #[test]
    fn a_plugin_missing_because_its_agent_could_not_be_read_falls_back() {
        let plugin = fstack();
        let route = Route::Plugin(plugin.id.clone());
        let mut rows = PluginRows::default();
        rows.open(&route, &snapshot(vec![plugin]));
        let mut unread = snapshot(Vec::new());
        unread
            .plugins
            .errors
            .push((PluginAgent::ClaudeCode, AppError::storage()));
        assert!(!rows.hold(&route, &unread));
    }
}
