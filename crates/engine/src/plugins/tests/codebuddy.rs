//! CodeBuddy's row, read from records shaped as CodeBuddy Code 2.188.1 writes them.

#[cfg(unix)]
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

/// CodeBuddy's records after each command `codebuddy` runs: `install` adds `review-kit`,
/// `update` moves `fstack` to 0.9.0, and `uninstall` removes it.
#[cfg(unix)]
fn record_steps(world: &World, bin: &Path) -> (PathBuf, String) {
    let records = world
        .home()
        .join(".codebuddy/plugins/installed_plugins.json");
    let mut state: serde_json::Value =
        serde_json::from_slice(&fs::read(&records).unwrap()).unwrap();
    let mut steps = String::new();
    for verb in ["install", "update", "uninstall"] {
        let plugins = state["plugins"].as_object_mut().unwrap();
        match verb {
            "install" => {
                plugins.insert(
                    "review-kit@claude-plugins-official".into(),
                    json!([{"scope": "user", "installPath": "/nowhere", "version": "1.0.0"}]),
                );
            }
            "update" => plugins["fstack@fedemas"][0]["version"] = json!("0.9.0"),
            _ => drop(plugins.remove("fstack@fedemas")),
        }
        let next = world.root.path().join(format!("{verb}.json"));
        write(&next, state.to_string());
        steps.push_str(&format!(
            "[ \"$2\" = {verb} ] && cp '{}' '{}'\n",
            next.display(),
            records.display()
        ));
    }
    let calls = world.root.path().join("calls");
    stub(
        bin,
        "codebuddy",
        &format!("echo \"$*\" >> '{}'\n{steps}exit 0", calls.display()),
    );
    (calls, state.to_string())
}

#[cfg(unix)]
#[test]
fn codebuddy_runs_its_own_commands_at_user_scope() {
    let world = World::new();
    world.codebuddy();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "codebuddy"]);
    let (calls, last) = record_steps(&world, &bin);
    let mut expected = tree(&world.home());
    expected.insert(
        world
            .home()
            .join(".codebuddy/plugins/installed_plugins.json"),
        last.into_bytes(),
    );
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
    let log = world.log();
    plugins.change(&installers, &install, &log).unwrap();
    let update = change("fstack", PluginAction::Update);
    plugins.change(&installers, &update, &log).unwrap();
    let uninstall = change("fstack", PluginAction::Uninstall);
    plugins.change(&installers, &uninstall, &log).unwrap();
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
    // Check 21: only what the installer wrote changed.
    assert_eq!(tree(&world.home()), expected);
}

/// CodeBuddy Code 2.188.1 exits 0 when a command fails, its reason on its error output, so a
/// command counts once its records show it done.
#[cfg(unix)]
#[test]
fn a_codebuddy_command_its_records_dont_show_fails_with_what_it_said() {
    let world = World::new();
    world.codebuddy();
    // A `review-kit` from another marketplace is another plugin, which doesn't show the install.
    let records = world
        .home()
        .join(".codebuddy/plugins/installed_plugins.json");
    let mut state: serde_json::Value =
        serde_json::from_slice(&fs::read(&records).unwrap()).unwrap();
    state["plugins"]["review-kit@acme"] =
        json!([{"scope": "user", "installPath": "/nowhere", "version": "1.0.0"}]);
    write(&records, state.to_string());
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "codebuddy"]);
    stub(
        &bin,
        "codebuddy",
        "[ \"$2\" = install ] && echo 'Plugin review-kit is not found in marketplace claude-plugins-official.' >&2\nexit 0",
    );
    let current = plugins.current().unwrap();
    let change = |name: &str, action| PluginChange {
        plugin: plugin_named(&current, name).id.clone(),
        agent: PluginAgent::CodeBuddy,
        action,
        confirmed: None,
    };
    let log = world.log();
    let claudes = current
        .plugins
        .iter()
        .find(|p| p.name == "review-kit" && p.install(PluginAgent::ClaudeCode).is_some())
        .unwrap()
        .id
        .clone();
    let plan = plugins
        .plan_install(&claudes, PluginAgent::CodeBuddy)
        .unwrap();
    let install = PluginChange {
        plugin: claudes,
        agent: PluginAgent::CodeBuddy,
        action: PluginAction::Install,
        confirmed: Some(plan),
    };
    let error = plugins.change(&installers, &install, &log).unwrap_err();
    assert_eq!(
        error.message,
        "Plugin review-kit is not found in marketplace claude-plugins-official."
    );
    let update = change("fstack", PluginAction::Update);
    let error = plugins.change(&installers, &update, &log).unwrap_err();
    assert_eq!(error.message, "CodeBuddy didn't update fstack.");
    let uninstall = change("fstack", PluginAction::Uninstall);
    let error = plugins.change(&installers, &uninstall, &log).unwrap_err();
    assert_eq!(error.message, "CodeBuddy didn't uninstall fstack.");
}
