//! Cortex Code's row, read from records shaped as Cortex Code 1.2.58 writes them, and its commands
//! against a fake `cortex`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Cortex Code's records under `home`: `team-review` from a Snowflake catalog, turned off, and,
    /// with `fstack`, Claude Code's `fstack` installed from its repository.
    pub(super) fn cortex(&self, home: &Path, fstack: bool) {
        let plugins = home.join("plugins");
        let review = plugins.join("team-review");
        write(
            &review.join(".cortex-plugin/plugin.json"),
            json!({"name": "team-review", "version": "2.0.0",
                "description": "Review checklists from the team catalog."})
            .to_string(),
        );
        skill(&review.join("skills"), "team-reviewing");
        let entry = |source: &str, active: bool| {
            json!({"source": source, "installedAt": "2026-12-03T10:25:40.328Z",
                "updatedAt": "2026-12-03T10:25:40.328Z", "active": active,
                "lastUpdateError": null})
        };
        let mut registry =
            json!({"team-review": entry("snow://skill_catalog/TEAM.KITS.REVIEW#1", false)});
        if fstack {
            let copy = plugins.join("fstack");
            write(
                &copy.join(".claude-plugin/plugin.json"),
                json!({"name": "fstack", "version": "0.9.0"}).to_string(),
            );
            for slug in FSTACK_SKILLS {
                skill(&copy.join("skills"), slug);
            }
            registry["fstack"] = entry("github:mastro993/fstack#main", true);
        }
        write(&plugins.join("registry.json"), registry.to_string());
    }
}

#[test]
fn cortex_codes_fstack_is_one_plugin_with_claude_codes_and_its_catalog_plugin_is_local() {
    let world = World::new();
    world.cortex(&world.home().join(".snowflake/cortex"), true);
    let found = world.read(&["claude-code", "cortex"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    assert_eq!(
        fstack.installs[1],
        PluginInstall {
            agent: PluginAgent::Cortex,
            version: Some("0.9.0".into()),
            off: false,
        }
    );
    let review = plugin(&found, "team-review");
    assert_eq!(review.source, PluginSource::Local);
    assert!(review.installs[0].off);
    assert_eq!(
        review.description,
        "Review checklists from the team catalog."
    );
    assert_eq!(
        found.files[&review.id].keys[&PluginAgent::Cortex],
        "team-review"
    );
}

#[test]
fn cortex_home_then_snowflake_home_move_its_records() {
    let mut world = World::new();
    let snowflake = world.root.path().join("snowflake");
    world.cortex(&snowflake.join("cortex"), false);
    assert!(world.read(&["cortex"]).plugins.is_empty());
    world
        .environment
        .insert("SNOWFLAKE_HOME".into(), snowflake.display().to_string());
    assert_eq!(world.read(&["cortex"]).plugins.len(), 1);
    world.environment.insert(
        "CORTEX_HOME".into(),
        world.root.path().join("elsewhere").display().to_string(),
    );
    assert!(world.read(&["cortex"]).plugins.is_empty());
}

#[test]
fn cortex_code_takes_only_a_claude_plugin_at_a_repositorys_root() {
    let world = World::new();
    world.cortex(&world.home().join(".snowflake/cortex"), false);
    let (plugins, ..) = setup_for(&world, &["claude-code", "cortex"]);
    let current = plugins.current().unwrap();
    // frontend-design lives in a folder of its marketplace's repository (P9).
    assert!(
        plugin_named(&current, "frontend-design")
            .cant_use
            .contains(&PluginAgent::Cortex)
    );
    // A catalog plugin has no source another agent installs from (A2).
    assert_eq!(
        plugin_named(&current, "team-review").no_source,
        [PluginAgent::ClaudeCode]
    );
}

#[cfg(unix)]
#[test]
fn cortex_code_installs_from_the_repository_and_updates_and_uninstalls_by_name() {
    let world = World::new();
    world.cortex(&world.home().join(".snowflake/cortex"), false);
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "cortex"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "cortex",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let plan = plugins
        .plan_install(&id("fstack"), PluginAgent::Cortex)
        .unwrap();
    assert_eq!(
        plan.commands,
        ["cortex plugin install https://github.com/mastro993/fstack --allow-mcp-servers"]
    );
    let change = |name: &str, action, confirmed| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Cortex,
        action,
        confirmed,
    };
    for change in [
        change("fstack", PluginAction::Install, Some(plan)),
        change("team-review", PluginAction::Update, None),
        change("team-review", PluginAction::Uninstall, None),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin install https://github.com/mastro993/fstack --allow-mcp-servers",
            "plugin update team-review",
            "plugin uninstall team-review",
        ]
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}
