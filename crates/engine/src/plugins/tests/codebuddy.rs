//! CodeBuddy's row, read from records shaped as CodeBuddy Code 2.188.1 writes them.

use super::commands::{setup_for, stub};
use super::*;

impl World {
    /// CodeBuddy's records: `fstack` from `fedemas` at 0.8.0, turned off, and the built-in
    /// `codebuddy-plugins-official`, which it fetched as a zip.
    pub(super) fn codebuddy(&self) {
        let home = self.home().join(".codebuddy");
        let plugins = home.join("plugins");
        let fstack = plugins.join("cache/fedemas/fstack/0.8.0");
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        write(
            &plugins.join("installed_plugins.json"),
            json!({"version": 2, "plugins": {"fstack@fedemas": [{"scope": "user",
                "installPath": fstack, "version": "0.8.0", "gitCommitSha": "d9e78ca5fbf5",
                "installedAt": "2026-11-20T10:00:00.000Z",
                "lastUpdated": "2026-11-20T10:00:00.000Z"}]}})
            .to_string(),
        );
        write(
            &plugins.join("known_marketplaces.json"),
            json!({
                "fedemas": {"manifestName": "fedemas", "type": "github",
                    "source": {"source": "github", "repo": "mastro993/fstack"},
                    "installLocation": plugins.join("marketplaces/fedemas"),
                    "autoUpdate": true},
                "codebuddy-plugins-official": {"type": "zip", "isBuiltIn": true,
                    "source": {"source": "zip", "url":
                        "https://download.codebuddy.cn/plugin-marketplace/codebuddy-plugins-official.zip"}},
            })
            .to_string(),
        );
        write(
            &plugins.join("marketplaces/fedemas/.claude-plugin/marketplace.json"),
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]}).to_string(),
        );
        write(
            &home.join("settings.json"),
            json!({"enabledPlugins": {"fstack@fedemas": false}}).to_string(),
        );
    }
}

#[test]
fn codebuddys_installs_list_beside_claude_codes_as_one_plugin() {
    let world = World::new();
    world.codebuddy();
    let found = world.read(&["claude-code", "codebuddy"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    assert_eq!(
        fstack.install(PluginAgent::CodeBuddy),
        Some(&PluginInstall {
            agent: PluginAgent::CodeBuddy,
            version: Some("0.8.0".into()),
            off: true,
        })
    );
    assert_eq!(fstack.installs.len(), 2);
    assert!(fstack.behind(PluginAgent::CodeBuddy));
    let known = &found.marketplaces[&PluginAgent::CodeBuddy];
    assert_eq!(known["fedemas"].as_deref(), Some("mastro993/fstack"));
    assert_eq!(known["codebuddy-plugins-official"], None);
}

#[test]
fn codebuddy_config_dir_moves_its_records() {
    let mut world = World::new();
    world.codebuddy();
    let moved = world.root.path().join("codebuddy");
    fs::rename(world.home().join(".codebuddy"), &moved).unwrap();
    assert!(world.read(&["codebuddy"]).plugins.is_empty());
    world
        .environment
        .insert("CODEBUDDY_CONFIG_DIR".into(), moved.display().to_string());
    assert_eq!(world.read(&["codebuddy"]).plugins.len(), 1);
}

#[cfg(unix)]
#[test]
fn codebuddy_runs_its_own_commands_at_user_scope() {
    let world = World::new();
    world.codebuddy();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "codebuddy"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "codebuddy",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let current = plugins.current().unwrap();
    let id = |name: &str| plugin_named(&current, name).id.clone();
    let change = |name: &str, action| PluginChange {
        plugin: id(name),
        agent: PluginAgent::CodeBuddy,
        action,
        confirmed: None,
    };
    // CodeBuddy lacks claude-plugins-official, so it adds it first from Claude Code's record.
    let plan = plugins
        .plan_install(&id("review-kit"), PluginAgent::CodeBuddy)
        .unwrap();
    assert_eq!(
        plan.commands,
        [
            "codebuddy plugin marketplace add anthropics/claude-plugins-official",
            "codebuddy plugin install review-kit@claude-plugins-official --scope user",
        ]
    );
    let install = PluginChange {
        confirmed: Some(plan),
        ..change("review-kit", PluginAction::Install)
    };
    plugins.change(&installers, &install).unwrap();
    plugins
        .change(&installers, &change("fstack", PluginAction::Update))
        .unwrap();
    plugins
        .change(&installers, &change("fstack", PluginAction::Uninstall))
        .unwrap();
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin marketplace add anthropics/claude-plugins-official",
            "plugin install review-kit@claude-plugins-official --scope user",
            "plugin update fstack@fedemas --scope user",
            "plugin uninstall fstack@fedemas --scope user",
        ]
    );
    // Check 21: reading and running a fake installer that writes nothing change nothing.
    assert_eq!(tree(&world.home()), before);
}
