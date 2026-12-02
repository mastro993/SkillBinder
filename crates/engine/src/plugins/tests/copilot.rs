//! GitHub Copilot's row, read from records shaped as Copilot CLI 1.0.118 writes them.

use super::*;

impl World {
    /// Copilot's records: it knows `fedemas` and has `agent-radar` from its built-in marketplace,
    /// turned off, `mattpocock-skills` straight from its repository, and, when `fstack`, `fstack`
    /// from `fedemas` at 0.8.0.
    pub(super) fn copilot(&self, fstack: bool) {
        let home = self.home().join(".copilot");
        let installed = home.join("installed-plugins");
        let fstack_root = installed.join("fedemas/fstack");
        for slug in FSTACK_SKILLS {
            skill(&fstack_root.join("skills"), slug);
        }
        let radar = installed.join("awesome-copilot/agent-radar");
        skill(&radar.join("skills"), "agent-radar");
        let matt = installed.join("_direct/mattpocock--skills-aa1f6f3b");
        skill(&matt.join("skills"), "grill-me");
        let github = |repo: &str| json!({"source": "github", "repo": repo});
        let mut records = vec![
            json!({"name": "agent-radar", "marketplace": "awesome-copilot", "enabled": true,
                "version": "1.0.1", "cache_path": radar,
                "installed_source": {"source": "github", "repo": "github/awesome-copilot",
                    "ref": "marketplace"}}),
            json!({"name": "mattpocock-skills", "marketplace": "", "version": "1.3.2",
                "cache_path": matt, "installed_source": github("mattpocock/skills"),
                "enabled": true, "source": github("mattpocock/skills")}),
        ];
        if fstack {
            records.push(
                json!({"name": "fstack", "marketplace": "fedemas", "version": "0.8.0",
                "cache_path": fstack_root, "installed_source": github("mastro993/fstack"),
                "enabled": true}),
            );
        }
        write(
            &home.join("config.json"),
            format!(
                "// User settings belong in settings.json.\n// This file is managed automatically.\n{}",
                json!({"askedSetupTerminals": [], "installedPlugins": records})
            ),
        );
        write(
            &home.join("settings.json"),
            json!({
                "extraKnownMarketplaces": {"fedemas": {"source": github("mastro993/fstack")}},
                "enabledPlugins": {"fstack@fedemas": true, "agent-radar@awesome-copilot": false},
            })
            .to_string(),
        );
    }
}

#[test]
fn copilots_installs_list_beside_claude_codes_as_one_plugin_each() {
    let world = World::new();
    world.copilot(true);
    let found = world.read(&["claude-code", "github-copilot"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    // Check 15: fstack from fedemas in both agents is one plugin, though Copilot records no
    // location for it; mattpocock-skills matches by its own repository.
    let fstack = plugin(&found, "fstack");
    let versions: Vec<(PluginAgent, Option<&str>)> = fstack
        .installs
        .iter()
        .map(|install| (install.agent, install.version.as_deref()))
        .collect();
    assert_eq!(
        versions,
        [
            (PluginAgent::ClaudeCode, Some("0.9.0")),
            (PluginAgent::GitHubCopilot, Some("0.8.0")),
        ]
    );
    assert_eq!(fstack.skills.len(), 10);
    // Check 9: only Copilot's install is behind.
    assert!(fstack.behind(PluginAgent::GitHubCopilot));
    assert!(!fstack.behind(PluginAgent::ClaudeCode));
    let matt = plugin(&found, "mattpocock-skills");
    assert_eq!(matt.installs.len(), 2);
    assert_eq!(
        found.files[&fstack.id].keys[&PluginAgent::GitHubCopilot],
        "fstack@fedemas"
    );
    assert_eq!(
        found.files[&matt.id].keys[&PluginAgent::GitHubCopilot],
        "mattpocock-skills"
    );
}

#[test]
fn a_plugin_from_its_marketplaces_repository_has_no_location_and_off_comes_from_settings() {
    let world = World::new();
    world.copilot(true);
    let found = world.read(&["github-copilot"]);
    let radar = plugin(&found, "agent-radar");
    assert_eq!(
        radar.source,
        PluginSource::Marketplace {
            name: "awesome-copilot".into(),
            repository: Some("github/awesome-copilot".into()),
            plugin: None,
        }
    );
    assert!(radar.installs[0].off);
    assert!(!plugin(&found, "fstack").installs[0].off);
    let known = &found.marketplaces[&PluginAgent::GitHubCopilot];
    assert_eq!(known["fedemas"].as_deref(), Some("mastro993/fstack"));
    assert_eq!(
        known["awesome-copilot"].as_deref(),
        Some("github/awesome-copilot")
    );
}

#[test]
fn a_copilot_install_from_a_repository_ref_is_not_pinned() {
    // Only Pi's update is confirmed to leave a ref in place (A10), so Copilot's keeps Update.
    let world = World::new();
    world.copilot(false);
    let config = world.home().join(".copilot/config.json");
    let records = fs::read_to_string(&config).unwrap().replace(
        "\"repo\":\"mattpocock/skills\"",
        "\"ref\":\"v1.3.2\",\"repo\":\"mattpocock/skills\"",
    );
    write(&config, records);
    let found = world.read(&["github-copilot"]);
    let matt = plugin(&found, "mattpocock-skills");
    assert!(
        matches!(&matt.source, PluginSource::Git(location) if location.git_ref.as_deref() == Some("v1.3.2")),
        "{:?}",
        matt.source
    );
    assert!(matt.pinned.is_empty());
}

#[test]
fn copilot_home_moves_its_records() {
    let mut world = World::new();
    world.copilot(true);
    let moved = world.root.path().join("copilot");
    fs::rename(world.home().join(".copilot"), &moved).unwrap();
    assert!(world.read(&["github-copilot"]).plugins.is_empty());
    world
        .environment
        .insert("COPILOT_HOME".into(), moved.display().to_string());
    let found = world.read(&["github-copilot"]);
    assert_eq!(found.plugins.len(), 3, "{:?}", found.errors);
}

#[test]
fn a_malformed_copilot_config_is_its_error() {
    let world = World::new();
    world.copilot(true);
    write(
        &world.home().join(".copilot/config.json"),
        "// managed\n{\"installedPlugins\": [",
    );
    let found = world.read(&["claude-code", "github-copilot"]);
    let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::GitHubCopilot]);
    // Claude Code's plugins still list.
    assert_eq!(found.plugins.len(), 5);
}
