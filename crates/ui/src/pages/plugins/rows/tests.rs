use super::{Rows, renamed};
use crate::snapshot_query::fixture::Fixture;
use crate::state::Route;
use skillbinder_proto::{
    AppError, AppSnapshot, Plugin, PluginAgent, PluginId, PluginInstall, PluginSource,
};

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
    let mut rows = Rows::default();
    rows.open(&route, &snapshot(vec![plugin.clone()]));
    assert!(!rows.hold(&route, &snapshot(vec![plugin.clone()])));
    assert!(rows.hold(&route, &snapshot(Vec::new())));
    let Some(kept) = rows.kept(&plugin.id) else {
        panic!("the page keeps its plugin")
    };
    assert_eq!(kept.name, "fstack");
    assert!(kept.installs.is_empty(), "Not installed everywhere");
    // Leaving the page drops it, so the next read falls back.
    rows.leave();
    assert!(rows.kept(&plugin.id).is_none());
    assert!(!rows.hold(&route, &snapshot(Vec::new())));
}

#[test]
fn a_failure_shows_under_its_row_only_while_its_page_is_open_until_the_next_command() {
    let plugin = fstack().id;
    let agent = PluginAgent::GitHubCopilot;
    let mut rows = Rows::default();
    let failed = || AppError::validation("copilot not found.");
    rows.fail(&Route::Library, plugin.clone(), agent, failed());
    assert!(rows.error(&plugin, agent).is_none(), "a page left drops it");
    let page = Route::Plugin(plugin.clone());
    rows.fail(&page, plugin.clone(), agent, failed());
    assert_eq!(rows.error(&plugin, agent), Some("copilot not found."));
    assert!(rows.error(&plugin, PluginAgent::ClaudeCode).is_none());
    assert!(rows.start(&plugin, agent, skillbinder_proto::PluginAction::Update));
    assert!(
        rows.error(&plugin, agent).is_none(),
        "the next command clears it"
    );
}

#[test]
fn an_agent_runs_one_plugin_command_at_a_time() {
    use skillbinder_proto::PluginAction::{Install, Update};
    let (plugin, other) = (fstack().id, PluginId("caveman".into()));
    let mut rows = Rows::default();
    assert!(rows.start(&plugin, PluginAgent::ClaudeCode, Update));
    assert!(!rows.start(&other, PluginAgent::ClaudeCode, Install));
    assert!(
        rows.start(&other, PluginAgent::Pi, Install),
        "other agents stay usable"
    );
    assert_eq!(rows.running(&plugin, PluginAgent::ClaudeCode), Some(Update));
    assert_eq!(rows.running(&other, PluginAgent::ClaudeCode), None);
    assert!(rows.busy(PluginAgent::ClaudeCode));
    rows.finish(PluginAgent::ClaudeCode);
    assert!(!rows.busy(PluginAgent::ClaudeCode));
}

/// `fstack` from `fedemas` under `id`, installed in `agents`.
fn from_fedemas(id: &str, agents: &[PluginAgent]) -> Plugin {
    let install = |agent: &PluginAgent| PluginInstall {
        agent: *agent,
        version: Some("0.9.0".into()),
        off: false,
    };
    Plugin {
        id: PluginId(id.into()),
        source: PluginSource::Marketplace {
            name: "fedemas".into(),
            repository: Some("mastro993/fstack".into()),
            plugin: None,
        },
        installs: agents.iter().map(install).collect(),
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
    let listed = snapshot(vec![located.clone()]);
    assert_eq!(renamed(&route, Some(&located), &listed), None);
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
    let elsewhere = snapshot(vec![other]);
    assert_eq!(renamed(&route, Some(&located), &elsewhere), None);
}

#[test]
fn a_plugin_missing_because_its_agent_could_not_be_read_falls_back() {
    let plugin = fstack();
    let route = Route::Plugin(plugin.id.clone());
    let mut rows = Rows::default();
    rows.open(&route, &snapshot(vec![plugin]));
    let mut unread = snapshot(Vec::new());
    let error = (PluginAgent::ClaudeCode, AppError::storage());
    unread.plugins.errors.push(error);
    assert!(!rows.hold(&route, &unread));
}
