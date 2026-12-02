//! Deep Agents' row, read from records shaped as Deep Agents Code 0.2.16 writes them, and its
//! commands against a fake `dcode`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

/// Where Deep Agents clones its built-in `langchain-plugins`: the SHA-256 of
/// `marketplace-github-langchain-ai/langchain-plugins`.
const BUILT_IN_CLONE: &str =
    "repository-feedad24123b123871d01310bc4796068e12a4f40af7b7c1f3c46ebe37a81ce9";

impl World {
    /// Deep Agents' records: it added `fedemas` and has `fstack` from it at 0.8.0, turned on, and
    /// `langchain-docs` from its built-in `langchain-plugins`, not turned on, so Off.
    pub(super) fn deepagents(&self) {
        let home = self.home().join(".deepagents");
        let state = home.join(".state");
        let cache = home.join("plugins/cache");
        let fstack = cache.join("fedemas-1f2e/fstack-9a8b/0.8.0-3c4d");
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        let docs = cache.join("langchain-plugins-5e6f/langchain-docs-7a8b/1.0.0-9c0d");
        skill(&docs.join("skills"), "langchain-docs");
        let fedemas = home.join("plugins/marketplaces/repository-0a1b");
        write(
            &fedemas.join(".claude-plugin/marketplace.json"),
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]}).to_string(),
        );
        write(
            &home
                .join("plugins/marketplaces")
                .join(BUILT_IN_CLONE)
                .join(".claude-plugin/marketplace.json"),
            json!({"name": "langchain-plugins", "plugins": [{"name": "langchain-docs",
                "source": "./plugins/langchain-docs"}]})
            .to_string(),
        );
        write(
            &state.join("installed_plugins.json"),
            json!({"version": 2, "plugins": {
                "fstack@fedemas": [{"installPath": fstack, "version": "0.8.0"}],
                "langchain-docs@langchain-plugins": [{"installPath": docs, "version": "1.0.0"}],
            }})
            .to_string(),
        );
        write(
            &state.join("plugin_state.json"),
            json!({"version": 1, "enabledPlugins": {"fstack@fedemas": true}}).to_string(),
        );
        write(
            &state.join("plugin_marketplaces.json"),
            json!({"version": 1, "marketplaces": {"fedemas": {"source_type": "github",
                "source": "mastro993/fstack", "install_location": fedemas}}})
            .to_string(),
        );
    }

    fn deepagents_state(&self) -> PathBuf {
        self.home().join(".deepagents/.state")
    }
}

#[test]
fn deep_agents_installs_list_beside_claude_codes_and_off_is_not_turned_on() {
    let world = World::new();
    world.deepagents();
    let found = world.read(&["claude-code", "deepagents"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    assert_eq!(
        fstack.installs[1],
        PluginInstall {
            agent: PluginAgent::DeepAgents,
            version: Some("0.8.0".into()),
            off: false,
        }
    );
    assert_eq!(fstack.skills.len(), 10);
    // Deep Agents updates one plugin, so its install one release behind gets Update.
    assert!(fstack.behind(PluginAgent::DeepAgents));
    assert_eq!(
        found.files[&fstack.id].keys[&PluginAgent::DeepAgents],
        "fstack@fedemas"
    );
    let docs = plugin(&found, "langchain-docs");
    assert!(docs.installs[0].off);
    assert_eq!(
        docs.source,
        PluginSource::Marketplace {
            name: "langchain-plugins".into(),
            repository: Some("langchain-ai/langchain-plugins".into()),
            plugin: Some(PluginLocation {
                repository: "langchain-ai/langchain-plugins".into(),
                path: Some("plugins/langchain-docs".into()),
                git_ref: None,
            }),
        }
    );
    assert_eq!(
        found.marketplaces[&PluginAgent::DeepAgents],
        BTreeMap::from([
            ("fedemas".to_owned(), Some("mastro993/fstack".to_owned())),
            (
                "langchain-plugins".to_owned(),
                Some("langchain-ai/langchain-plugins".to_owned())
            ),
        ])
    );
}

#[test]
fn a_removed_built_in_marketplace_is_not_known() {
    let world = World::new();
    world.deepagents();
    write(
        &world.deepagents_state().join("plugin_marketplaces.json"),
        json!({"version": 1, "marketplaces": {"langchain-plugins": null}}).to_string(),
    );
    let found = world.read(&["deepagents"]);
    assert!(found.marketplaces[&PluginAgent::DeepAgents].is_empty());
}

#[test]
fn the_plugin_cache_moves_the_built_in_clone_and_a_url_marketplace_has_no_repository() {
    let mut world = World::new();
    world.deepagents();
    let docs_location = |world: &World| {
        let found = world.read(&["deepagents"]);
        match &plugin(&found, "langchain-docs").source {
            PluginSource::Marketplace { plugin, .. } => plugin.clone(),
            other => panic!("{other:?}"),
        }
    };
    let marketplaces = world.home().join(".deepagents/plugins/marketplaces");
    let cache = world.home().join("dcode-cache/marketplaces");
    fs::create_dir_all(&cache).unwrap();
    fs::rename(
        marketplaces.join(BUILT_IN_CLONE),
        cache.join(BUILT_IN_CLONE),
    )
    .unwrap();
    assert_eq!(docs_location(&world), None);
    world.environment.insert(
        "DEEPAGENTS_CODE_PLUGIN_CACHE_DIR".into(),
        "~/dcode-cache".into(),
    );
    assert!(docs_location(&world).is_some());
    // A `url` marketplace is a `marketplace.json` to download, not a repository to add.
    write(
        &world.deepagents_state().join("plugin_marketplaces.json"),
        json!({"version": 1, "marketplaces": {"fedemas": {"source_type": "url",
            "source": "https://example.com/marketplace.json"}}})
        .to_string(),
    );
    let found = world.read(&["deepagents"]);
    assert_eq!(
        found.marketplaces[&PluginAgent::DeepAgents]["fedemas"],
        None
    );
}

#[test]
fn deepagents_home_moves_its_records_and_a_bad_record_is_its_error() {
    let mut world = World::new();
    world.deepagents();
    let moved = world.home().join("profiles/work");
    fs::create_dir_all(moved.parent().unwrap()).unwrap();
    fs::rename(world.home().join(".deepagents"), &moved).unwrap();
    assert!(world.read(&["deepagents"]).plugins.is_empty());
    world
        .environment
        .insert("DEEPAGENTS_HOME".into(), "~/profiles/work".into());
    assert_eq!(world.read(&["deepagents"]).plugins.len(), 2);
    for record in [
        "{\"version\": 2, \"plugins\": ",
        "{\"version\": 3, \"plugins\": {}}",
    ] {
        write(&moved.join(".state/installed_plugins.json"), record);
        let found = world.read(&["claude-code", "deepagents"]);
        let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
        assert_eq!(agents, [PluginAgent::DeepAgents]);
        assert_eq!(found.plugins.len(), 5, "Claude Code's plugins still list");
    }
}

#[cfg(unix)]
#[test]
fn deep_agents_commands_run_dcode_and_change_only_what_it_writes() {
    let world = World::new();
    world.deepagents();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "deepagents"]);
    let records = world.deepagents_state().join("installed_plugins.json");
    let mut after: serde_json::Value =
        serde_json::from_slice(&fs::read(&records).unwrap()).unwrap();
    after["plugins"]
        .as_object_mut()
        .unwrap()
        .remove("langchain-docs@langchain-plugins");
    let after = after.to_string();
    let next = world.root.path().join("next.json");
    write(&next, &after);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "dcode",
        &format!(
            "echo \"$*\" >> '{}'\n[ \"$2\" = uninstall ] && cp '{}' '{}'\nexit 0",
            calls.display(),
            next.display(),
            records.display()
        ),
    );
    let mut expected = tree(&world.home());
    expected.insert(records.clone(), after.into_bytes());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let change = |name: &str, action| PluginChange {
        plugin: id(name),
        agent: PluginAgent::DeepAgents,
        action,
        confirmed: None,
    };

    // Deep Agents lacks claude-plugins-official, so its install adds it first.
    let frontend = id("frontend-design");
    let plan = plugins
        .plan_install(&frontend, PluginAgent::DeepAgents)
        .unwrap();
    assert_eq!(
        plan.commands,
        [
            "dcode plugin marketplace add anthropics/claude-plugins-official",
            "dcode plugin install frontend-design@claude-plugins-official",
        ]
    );
    let install = PluginChange {
        confirmed: Some(plan),
        ..change("frontend-design", PluginAction::Install)
    };
    for change in [
        change("fstack", PluginAction::Update),
        change("langchain-docs", PluginAction::Uninstall),
        install,
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin update fstack@fedemas",
            "plugin uninstall langchain-docs@langchain-plugins",
            "plugin marketplace add anthropics/claude-plugins-official",
            "plugin install frontend-design@claude-plugins-official",
        ]
    );
    // Check 21: only what the installer wrote changed.
    assert_eq!(tree(&world.home()), expected);
}
