//! Droid's row, read from records shaped as Droid 1.25.0 writes them.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Droid's records: it knows `mastro993/fstack`, which it names `fstack` though its listing
    /// says `fedemas`; with `installed`, it has `fstack` from it at 0.8.0, turned off, and an
    /// `expo` for one project.
    pub(super) fn droid(&self, installed: bool) {
        let home = self.home().join(".factory");
        let plugins = home.join("plugins");
        let clone = plugins.join("marketplaces/fstack");
        write(
            &plugins.join("known_marketplaces/fstack-a3fd608dda39.json"),
            json!({"name": "fstack", "entry": {"autoUpdate": true,
                "source": {"source": "github", "repo": "mastro993/fstack"},
                "installLocation": clone, "lastUpdated": "2026-12-02T15:12:25.605Z"}})
            .to_string(),
        );
        write(
            &clone.join(".claude-plugin/marketplace.json"),
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]}).to_string(),
        );
        if !installed {
            return;
        }
        let fstack = plugins.join("cache/fstack-a3fd608dda39/fstack-a3fd608dda39/d9e78ca5fbf5");
        write(
            &fstack.join(".factory-plugin/plugin.json"),
            json!({"name": "fstack", "version": "0.8.0",
                "description": "Agent skills for everyday software engineering work."})
            .to_string(),
        );
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        let record = |scope: &str, id: &str, path: &Path, market: &str| {
            json!({"schemaVersion": 1, "pluginId": id, "entry": {"scope": scope,
                "installPath": path, "version": "d9e78ca5fbf5", "source": market,
                "externalSource": null, "installedAt": "2026-12-02T15:15:14.343Z",
                "portableOnly": false}})
            .to_string()
        };
        let installs = plugins.join("installed_plugins");
        write(
            &installs.join("fstack-fstack-user-08c4a5014982.json"),
            record("user", "fstack@fstack", &fstack, "fstack"),
        );
        write(
            &installs.join("expo-fstack-project-1f2e3d4c5b6a.json"),
            record(
                "project",
                "expo@fstack",
                &plugins.join("cache/expo"),
                "fstack",
            ),
        );
        write(
            &home.join("settings.json"),
            json!({"extraKnownMarketplaces": {"fstack": {"source":
                {"source": "github", "repo": "mastro993/fstack"}}},
                "enabledPlugins": {"fstack@fstack": false}})
            .to_string(),
        );
    }
}

#[test]
fn droids_install_lists_by_its_marketplaces_listing_beside_claude_codes() {
    let world = World::new();
    world.droid(true);
    let found = world.read(&["claude-code", "droid"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    // The release comes from the converted manifest, not the commit Droid records.
    assert_eq!(
        fstack.install(PluginAgent::Droid),
        Some(&PluginInstall {
            agent: PluginAgent::Droid,
            version: Some("0.8.0".into()),
            off: true,
        })
    );
    assert_eq!(fstack.installs.len(), 2);
    assert!(fstack.behind(PluginAgent::Droid));
    assert!(found.plugins.iter().all(|plugin| plugin.name != "expo"));
    let known = &found.marketplaces[&PluginAgent::Droid];
    assert_eq!(known["fedemas"].as_deref(), Some("mastro993/fstack"));
    // Alone, the plugin's description comes from `.factory-plugin/plugin.json`.
    let alone = world.read(&["droid"]);
    let fstack = plugin(&alone, "fstack");
    assert_eq!(
        fstack.description,
        "Agent skills for everyday software engineering work."
    );
    assert_eq!(fstack.skills.len(), FSTACK_SKILLS.len());
}

#[test]
fn droid_names_a_marketplace_after_its_repository() {
    for (repository, name) in [
        ("mastro993/fstack", "fstack"),
        (
            "https://github.com/anthropics/claude-plugins-official.git",
            "claude-plugins-official",
        ),
        ("git@github.com:acme/agent-plugins.git", "agent-plugins"),
    ] {
        assert_eq!(super::super::droid::marketplace_name(repository), name);
    }
}

#[test]
fn droid_installs_under_its_own_name_for_the_marketplace() {
    let current = |world: &World| {
        let (plugins, ..) = setup_for(world, &["claude-code", "droid"]);
        let id = plugin_named(&plugins.current().unwrap(), "fstack")
            .id
            .clone();
        plugins.plan_install(&id, PluginAgent::Droid).unwrap()
    };
    // Droid knows `fedemas` as `fstack`, so nothing is added.
    let knows = World::new();
    knows.droid(false);
    let plan = current(&knows);
    assert_eq!(plan.marketplace, None);
    assert_eq!(
        plan.commands,
        ["droid plugin install fstack@fstack --scope user"]
    );
    // Lacking it, Droid adds the repository, which it will name `fstack`.
    let lacks = World::new();
    let plan = current(&lacks);
    assert_eq!(
        plan.commands,
        [
            "droid plugin marketplace add mastro993/fstack",
            "droid plugin install fstack@fstack --scope user",
        ]
    );
}

#[cfg(unix)]
#[test]
fn droid_runs_its_own_commands_at_user_scope_and_writes_nothing_else() {
    let world = World::new();
    world.droid(true);
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "droid"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "droid",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let current = plugins.current().unwrap();
    let id = |name: &str| plugin_named(&current, name).id.clone();
    let change = |name: &str, action| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Droid,
        action,
        confirmed: None,
    };
    let plan = plugins
        .plan_install(&id("review-kit"), PluginAgent::Droid)
        .unwrap();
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
            "plugin update fstack@fstack --scope user",
            "plugin uninstall fstack@fstack --scope user",
        ]
    );
    // Check 21: reading and running a fake installer that writes nothing change nothing.
    assert_eq!(tree(&world.home()), before);
}
