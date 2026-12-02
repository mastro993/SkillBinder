//! Qoder's row, read from records shaped as Qoder CLI 1.1.104 writes them, and its commands
//! against a fake `qodercli`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Qoder's records under `config`: `fstack` from `fedemas` at 0.8.0, turned off, and
    /// `frontend-design` installed for one project only.
    pub(super) fn qoder(&self, config: &Path) {
        let plugins = config.join("plugins");
        let fstack = plugins.join("cache/fedemas/fstack/0.8.0");
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        let frontend = plugins.join("cache/claude-plugins-official/frontend-design/1.1.1");
        skill(&frontend.join("skills"), "frontend-design");
        write(
            &plugins.join("installed_plugins_v2.json"),
            json!({"version": 2, "plugins": {
                "fstack@fedemas": [{"scope": "user", "installPath": fstack, "version": "0.8.0",
                    "installedAt": "2026-11-20T10:00:00.000Z"}],
                "frontend-design@claude-plugins-official": [{"scope": "project",
                    "projectPath": "/work/app", "installPath": frontend, "version": "1.1.1"}],
            }})
            .to_string(),
        );
        write(
            &plugins.join("known_marketplaces.json"),
            json!({"fedemas": {"source": {"source": "github", "repo": "mastro993/fstack"},
                "installLocation": plugins.join("marketplaces/fedemas"),
                "lastUpdated": "2026-11-20T10:00:00.000Z"}})
            .to_string(),
        );
        write(
            &plugins.join("marketplaces/fedemas/.claude-plugin/marketplace.json"),
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]}).to_string(),
        );
        write(
            &config.join("settings.json"),
            json!({"enabledPlugins": {"fstack@fedemas": false}}).to_string(),
        );
    }
}

#[test]
fn qoders_user_installs_list_beside_claude_codes_and_off_comes_from_settings() {
    let world = World::new();
    world.qoder(&world.home().join(".qoder"));
    let found = world.read(&["claude-code", "qoder"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    assert_eq!(
        fstack.installs[1],
        PluginInstall {
            agent: PluginAgent::Qoder,
            version: Some("0.8.0".into()),
            off: true,
        }
    );
    assert!(fstack.behind(PluginAgent::Qoder));
    let frontend = plugin(&found, "frontend-design");
    assert!(
        frontend.install(PluginAgent::Qoder).is_none(),
        "project scope"
    );
    assert_eq!(
        found.marketplaces[&PluginAgent::Qoder],
        BTreeMap::from([("fedemas".to_owned(), Some("mastro993/fstack".to_owned()))])
    );
}

#[test]
fn qoders_variables_move_its_records_and_a_bad_record_is_its_error() {
    let mut world = World::new();
    let config = world.root.path().join("qoder");
    world.qoder(&config);
    assert!(world.read(&["qoder"]).plugins.is_empty());
    world
        .environment
        .insert("QODER_CONFIG_DIR".into(), config.display().to_string());
    assert_eq!(world.read(&["qoder"]).plugins.len(), 1);
    // QODER_CLI_HOME holds `.qoder`; the plugins folder moves on its own.
    world.environment.clear();
    let cli_home = world.root.path().join("cli-home");
    fs::create_dir_all(cli_home.join(".qoder")).unwrap();
    fs::rename(
        config.join("settings.json"),
        cli_home.join(".qoder/settings.json"),
    )
    .unwrap();
    fs::rename(config.join("plugins"), world.home().join("qoder-plugins")).unwrap();
    world
        .environment
        .insert("QODER_CLI_HOME".into(), cli_home.display().to_string());
    world
        .environment
        .insert("QODER_PLUGIN_CACHE_DIR".into(), "~/qoder-plugins".into());
    let found = world.read(&["qoder"]);
    assert!(plugin(&found, "fstack").installs[0].off);
    write(
        &world.home().join("qoder-plugins/installed_plugins_v2.json"),
        "{\"version\": 1, \"plugins\": {}}",
    );
    let found = world.read(&["qoder"]);
    let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::Qoder]);
}

#[cfg(unix)]
#[test]
fn qoder_commands_run_qodercli_at_user_scope_and_write_nothing_else() {
    let world = World::new();
    world.qoder(&world.home().join(".qoder"));
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "qoder"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "qodercli",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let plan = plugins
        .plan_install(&id("review-kit"), PluginAgent::Qoder)
        .unwrap();
    assert_eq!(
        plan.commands,
        [
            "qodercli plugin marketplace add anthropics/claude-plugins-official",
            "qodercli plugin install review-kit@claude-plugins-official --scope user",
        ]
    );
    let change = |name: &str, action, confirmed| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Qoder,
        action,
        confirmed,
    };
    for change in [
        change("fstack", PluginAction::Update, None),
        change("fstack", PluginAction::Uninstall, None),
        change("review-kit", PluginAction::Install, Some(plan)),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin update fstack@fedemas --scope user",
            "plugin uninstall fstack@fedemas --scope user",
            "plugin marketplace add anthropics/claude-plugins-official",
            "plugin install review-kit@claude-plugins-official --scope user",
        ]
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}
