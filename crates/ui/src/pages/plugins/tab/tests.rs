use super::{Nothing, installed_in, matching, nothing_shown};
use skillbinder_proto::{
    AppError, Plugin, PluginAgent, PluginId, PluginInstall, PluginSource, PluginsSnapshot,
};

fn plugin(name: &str, agents: &[PluginAgent]) -> Plugin {
    let install = |agent: &PluginAgent| PluginInstall {
        agent: *agent,
        version: None,
        off: false,
    };
    Plugin {
        id: PluginId(name.to_owned()),
        name: name.to_owned(),
        description: "Ships fstack-like skills".to_owned(),
        source: PluginSource::Local,
        skills: Vec::new(),
        installs: agents.iter().map(install).collect(),
        no_source: Vec::new(),
        cant_use: Vec::new(),
        pinned: Vec::new(),
    }
}

#[test]
fn search_matches_plugin_names_ignoring_case() {
    let snapshot = PluginsSnapshot {
        plugins: vec![plugin("caveman", &[]), plugin("fstack", &[])],
        errors: Vec::new(),
        reading: false,
    };
    let names = |query: &str| -> Vec<String> {
        let found = matching(&snapshot, query).into_iter();
        found.map(|plugin| plugin.name.clone()).collect()
    };
    assert_eq!(names(""), ["caveman", "fstack"]);
    assert_eq!(names(" FST "), ["fstack"]);
    assert_eq!(names("skills"), Vec::<String>::new());
}

#[test]
fn an_empty_tab_says_why() {
    let mut snapshot = PluginsSnapshot {
        reading: false,
        ..PluginsSnapshot::default()
    };
    assert_eq!(nothing_shown(&snapshot), Nothing::NoPlugins);
    let error = (PluginAgent::ClaudeCode, AppError::storage());
    snapshot.errors.push(error);
    assert_eq!(nothing_shown(&snapshot), Nothing::Unread);
    snapshot.plugins.push(plugin("fstack", &[]));
    assert_eq!(nothing_shown(&snapshot), Nothing::NoMatch);
}

#[test]
fn the_agents_tooltip_names_each_agents_own_word() {
    use PluginAgent::{ClaudeCode, GeminiCli, Pi};
    let plugin = plugin("fstack", &[ClaudeCode, Pi, GeminiCli]);
    assert_eq!(
        installed_in(&plugin),
        "Installed in Claude Code as a plugin\nInstalled in Pi as a package\n\
         Installed in Gemini CLI as an extension"
    );
}
