//! Kode's row, read from records shaped as Kode 2.2.1 writes them, and its commands against a
//! fake `kode`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Kode's records under `base`: `fstack` from `fedemas` with its manifest, `notes-pack`, a
    /// skill pack turned off, and `frontend-design` for one project only.
    pub(super) fn kode(&self, base: &Path) {
        let plugins = base.join("plugins");
        let fstack = plugins.join("installed/fstack/fedemas");
        write(
            &fstack.join(".claude-plugin/plugin.json"),
            json!({"name": "fstack"}).to_string(),
        );
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        skill(&base.join("skills"), "notes");
        let record = |plugin: &str, market: &str| {
            json!({"plugin": plugin, "marketplace": market, "scope": "user",
                "isEnabled": true, "installedAt": "2026-11-20T10:00:00.000Z",
                "skills": [], "commands": [], "sourceMarketplacePath": "github:mastro993/fstack"})
        };
        let mut fstack_record = record("fstack", "fedemas");
        fstack_record["kind"] = json!("plugin-pack");
        fstack_record["pluginRoot"] = json!(fstack);
        let mut notes = record("notes-pack", "fedemas");
        notes["kind"] = json!("skill-pack");
        notes["isEnabled"] = json!(false);
        notes["skills"] = json!(["notes"]);
        let mut frontend = record("frontend-design", "claude-plugins-official");
        frontend["scope"] = json!("project");
        frontend["projectPath"] = json!("/work/app");
        write(
            &base.join("installed-skill-plugins.json"),
            json!({"fstack@fedemas": fstack_record, "notes-pack@fedemas": notes,
                "frontend-design@claude-plugins-official": frontend})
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
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"},
                {"name": "notes-pack", "source": "./", "skills": ["./notes"]}]})
            .to_string(),
        );
    }
}

#[test]
fn kodes_user_installs_list_beside_claude_codes_without_a_version() {
    let world = World::new();
    world.kode(&world.home().join(".kode"));
    let found = world.read(&["claude-code", "kode"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    assert_eq!(
        fstack.installs[1],
        PluginInstall {
            agent: PluginAgent::Kode,
            version: None,
            off: false,
        }
    );
    assert_eq!(fstack.skills.len(), 10);
    // Kode records no version and has no plugin update (A8).
    assert!(!fstack.behind(PluginAgent::Kode));
    // A skill pack's skills are loose in Kode's skills folder, which the scan reads.
    let notes = plugin(&found, "notes-pack");
    assert!(notes.installs[0].off);
    assert!(notes.skills.is_empty());
    assert!(
        plugin(&found, "frontend-design")
            .install(PluginAgent::Kode)
            .is_none(),
        "project scope"
    );
}

#[test]
fn kode_config_dir_then_claude_config_dir_move_its_records() {
    let mut world = World::new();
    let base = world.root.path().join("kode");
    world.kode(&base);
    assert!(world.read(&["kode"]).plugins.is_empty());
    // Kode 2.2.1 falls back to CLAUDE_CONFIG_DIR.
    world
        .environment
        .insert("CLAUDE_CONFIG_DIR".into(), base.display().to_string());
    assert_eq!(world.read(&["kode"]).plugins.len(), 2);
    world.environment.insert(
        "KODE_CONFIG_DIR".into(),
        world.root.path().join("elsewhere").display().to_string(),
    );
    assert!(world.read(&["kode"]).plugins.is_empty());
    world
        .environment
        .insert("KODE_CONFIG_DIR".into(), base.display().to_string());
    write(
        &base.join("installed-skill-plugins.json"),
        "{\"fstack\": 1}",
    );
    let found = world.read(&["kode"]);
    let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::Kode]);
}

#[cfg(unix)]
#[test]
fn kode_commands_run_kode_at_user_scope_and_it_has_no_update() {
    let world = World::new();
    world.kode(&world.home().join(".kode"));
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "kode"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "kode",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let plan = plugins
        .plan_install(&id("frontend-design"), PluginAgent::Kode)
        .unwrap();
    assert_eq!(
        plan.commands,
        [
            "kode plugin marketplace add anthropics/claude-plugins-official",
            "kode plugin install frontend-design@claude-plugins-official --scope user",
        ]
    );
    let change = |name: &str, action, confirmed| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Kode,
        action,
        confirmed,
    };
    let update = change("fstack", PluginAction::Update, None);
    assert_eq!(
        plugins
            .change(&installers, &update, &world.log())
            .unwrap_err()
            .message,
        "Kode's installer can't do this."
    );
    for change in [
        change("fstack", PluginAction::Uninstall, None),
        change("frontend-design", PluginAction::Install, Some(plan)),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin uninstall fstack@fedemas --scope user",
            "plugin marketplace add anthropics/claude-plugins-official",
            "plugin install frontend-design@claude-plugins-official --scope user",
        ]
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}
