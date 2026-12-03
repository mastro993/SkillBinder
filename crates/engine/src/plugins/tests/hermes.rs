//! Hermes Agent's row, read from records shaped as Hermes Agent 0.23.6 writes them, and its
//! commands against a fake `hermes`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Hermes Agent's plugins under `home`: `academic-writing`, an Agent Plugins package from its
    /// repository, turned on; `scratch`, one from a folder, turned off; and `chrome-profiles`, a
    /// native Python plugin, never listed (P10).
    pub(super) fn hermes(&self, home: &Path) {
        let plugins = home.join("plugins");
        let writing = plugins.join("academic-writing");
        write(
            &writing.join("plugin.json"),
            json!({"$schema": "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json",
                "name": "academic-writing", "version": "1.0.0",
                "description": "Academic writing, claim first."})
            .to_string(),
        );
        skill(&writing.join("skills"), "academic-writing");
        write(
            &plugins.join("scratch/plugin.json"),
            json!({"name": "scratch", "version": "0.1.0"}).to_string(),
        );
        let chrome = plugins.join("chrome-profiles");
        write(&chrome.join("plugin.yaml"), "name: chrome-profiles\n");
        write(&chrome.join("plugin.json"), "{}");
        self.hermes_metadata(home, false);
        write(
            &home.join("config.yaml"),
            "model:\n  default: hermes\nplugins:\n  enabled:\n    - academic-writing\n    - \
             chrome-profiles\n  disabled: []\n  entries:\n    academic-writing:\n      \
             allow_tool_override: false\n_config_version: 56\n",
        );
    }

    fn hermes_metadata(&self, home: &Path, pinned: bool) {
        write(
            &home.join("plugins/.install-metadata.json"),
            json!({"academic-writing": {"pinned": pinned,
                "revision": "e65bd9d8bf8ed8b9af809e5aff8237d76370876d",
                "source": "https://github.com/northwind/academic-writing.git"},
                "chrome-profiles": {"pinned": false, "revision": "0123456",
                "source": "https://github.com/northwind/chrome-profiles.git"}})
            .to_string(),
        );
    }
}

#[test]
fn hermes_lists_its_agent_plugins_packages_with_their_repository_and_off() {
    let world = World::new();
    world.hermes(&world.home().join(".hermes"));
    let found = world.read(&["hermes-agent"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let names: Vec<_> = found.plugins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["academic-writing", "scratch"]);
    let writing = plugin(&found, "academic-writing");
    assert_eq!(
        writing.source.repository(),
        Some("github.com/northwind/academic-writing")
    );
    assert_eq!(
        writing.installs,
        [PluginInstall {
            agent: PluginAgent::HermesAgent,
            version: Some("1.0.0".into()),
            off: false,
        }]
    );
    assert_eq!(writing.skills[0].slug, "academic-writing");
    assert!(writing.pinned.is_empty());
    // A plugin missing from `plugins.enabled` is off: Hermes' plugins are opt-in.
    let scratch = plugin(&found, "scratch");
    assert_eq!(scratch.source, PluginSource::Local);
    assert!(scratch.installs[0].off);
}

#[test]
fn hermes_home_moves_its_records_and_a_pinned_install_never_updates() {
    let mut world = World::new();
    let home = world.root.path().join("hermes");
    world.hermes(&home);
    assert!(world.read(&["hermes-agent"]).plugins.is_empty());
    world
        .environment
        .insert("HERMES_HOME".into(), home.display().to_string());
    world.hermes_metadata(&home, true);
    let found = world.read(&["hermes-agent"]);
    let writing = plugin(&found, "academic-writing");
    assert_eq!(writing.pinned, [PluginAgent::HermesAgent]);
    write(&home.join("config.yaml"), "plugins: [unclosed\n");
    let agents: Vec<_> = world
        .read(&["hermes-agent"])
        .errors
        .iter()
        .map(|(agent, _)| *agent)
        .collect();
    assert_eq!(agents, [PluginAgent::HermesAgent]);
}

#[test]
fn hermes_takes_only_an_agent_plugins_package_at_a_repositorys_root() {
    let world = World::new();
    world.hermes(&world.home().join(".hermes"));
    let (plugins, ..) = setup_for(&world, &["claude-code", "hermes-agent"]);
    let current = plugins.current().unwrap();
    // fstack is a Claude Code plugin with no Agent Plugins manifest (P9).
    assert!(
        plugin_named(&current, "fstack")
            .cant_use
            .contains(&PluginAgent::HermesAgent)
    );
    let writing = plugin_named(&current, "academic-writing");
    assert_eq!(writing.cant_use, [PluginAgent::ClaudeCode]);
}

#[cfg(unix)]
#[test]
fn hermes_installs_turned_on_and_updates_and_removes_by_name() {
    let world = World::new();
    let hermes = world.home().join(".hermes");
    world.hermes(&hermes);
    // Goose's copy of the package, from its repository, which Hermes lacks.
    let goose = world.home().join(".agents/plugins/lint-kit");
    write(
        &goose.join("plugin.json"),
        json!({"name": "lint-kit", "version": "1.0.0"}).to_string(),
    );
    write(
        &goose.join(".goose-plugin-install.json"),
        json!({"source": "https://github.com/northwind/lint-kit", "source_type": "git",
            "format": "open-plugins"})
        .to_string(),
    );
    let (plugins, installers, bin) = setup_for(&world, &["hermes-agent", "goose"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "hermes",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let plan = plugins
        .plan_install(&id("lint-kit"), PluginAgent::HermesAgent)
        .unwrap();
    assert_eq!(
        plan.commands,
        ["hermes plugins install https://github.com/northwind/lint-kit --enable --yes-deps"]
    );
    let change = |name: &str, action, confirmed| PluginChange {
        plugin: id(name),
        agent: PluginAgent::HermesAgent,
        action,
        confirmed,
    };
    for change in [
        change("lint-kit", PluginAction::Install, Some(plan)),
        change("academic-writing", PluginAction::Update, None),
        change("academic-writing", PluginAction::Uninstall, None),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugins install https://github.com/northwind/lint-kit --enable --yes-deps",
            "plugins update academic-writing",
            "plugins remove academic-writing",
        ]
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}
