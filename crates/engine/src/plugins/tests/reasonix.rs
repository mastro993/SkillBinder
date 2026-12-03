//! Reasonix's row, read from records shaped as Reasonix 2.61.0 writes them, and its commands
//! against a fake `reasonix`.

#[cfg(unix)]
use super::commands::{setup_for, stub};
use super::*;

impl World {
    /// Reasonix's packages: `frontend-design` from its folder of `claude-plugins-official`'s
    /// repository, and `scratch` from a local folder, turned off.
    pub(super) fn reasonix(&self) {
        let home = self.home().join(".reasonix");
        let frontend = home.join("plugins/frontend-design");
        write(
            &frontend.join(".claude-plugin/plugin.json"),
            json!({"name": "frontend-design", "version": "1.1.1"}).to_string(),
        );
        skill(&frontend.join("skills"), "frontend-design");
        skill(&home.join("plugins/scratch/skills"), "drafting");
        let package = |name: &str, source: &str, version: &str, enabled: bool| {
            json!({"name": name, "source": source, "root": format!("plugins/{name}"),
                "version": version, "description": format!("The {name} plugin."),
                "manifestKind": "claude", "enabled": enabled,
                "commit": "e599fbcef8b361848e833ec5e3f5de10f450dac7", "generation": 1})
        };
        self.reasonix_packages(&json!({"version": 1, "plugins": [
            package("frontend-design",
                "https://github.com/anthropics/claude-plugins-official/tree/main/plugins/frontend-design",
                "1.1.1", true),
            package("scratch", "/work/scratch", "0.1.0", false),
        ]}));
    }

    fn reasonix_packages(&self, packages: &serde_json::Value) {
        write(
            &self.home().join(".reasonix/plugin-packages.json"),
            packages.to_string(),
        );
    }
}

#[test]
fn reasonix_packages_list_and_one_from_a_marketplace_folder_joins_claude_codes() {
    let world = World::new();
    world.reasonix();
    let found = world.read(&["claude-code", "reasonix"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    // Its folder of the marketplace's repository is the plugin's own location (A5).
    let frontend = plugin(&found, "frontend-design");
    let agents: Vec<_> = frontend.installs.iter().map(|i| i.agent).collect();
    assert_eq!(agents, [PluginAgent::ClaudeCode, PluginAgent::Reasonix]);
    assert_eq!(frontend.installs[1].version.as_deref(), Some("1.1.1"));
    let scratch = plugin(&found, "scratch");
    assert_eq!(scratch.source, PluginSource::Local);
    assert!(scratch.installs[0].off);
    assert_eq!(scratch.description, "The scratch plugin.");
    assert_eq!(scratch.skills[0].slug, "drafting");
}

#[test]
fn reasonix_takes_only_a_repository_on_github() {
    let world = World::new();
    world.reasonix();
    let cortex = world.home().join(".snowflake/cortex");
    world.cortex(&cortex, true);
    let kit = cortex.join("plugins/northwind-kit");
    write(
        &kit.join(".claude-plugin/plugin.json"),
        json!({"name": "northwind-kit"}).to_string(),
    );
    let registry = cortex.join("plugins/registry.json");
    let mut entries: serde_json::Value =
        serde_json::from_slice(&fs::read(&registry).unwrap()).unwrap();
    entries["northwind-kit"] =
        json!({"source": "https://git.example.com/northwind/kit.git#main", "active": true});
    write(&registry, entries.to_string());
    let found = world.read(&["cortex", "reasonix"]);
    // Check 17: Reasonix reads GitHub only (P9).
    assert_eq!(
        plugin(&found, "northwind-kit").cant_use,
        [PluginAgent::Reasonix]
    );
    assert!(plugin(&found, "fstack").cant_use.is_empty());
}

#[test]
fn another_version_of_reasonixs_packages_is_its_error() {
    let world = World::new();
    world.reasonix_packages(&json!({"version": 2, "plugins": []}));
    let found = world.read(&["reasonix"]);
    let agents: Vec<_> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::Reasonix]);
}

#[cfg(unix)]
#[test]
fn reasonix_installs_from_the_repository_and_removes_by_name_and_has_no_update() {
    let world = World::new();
    world.reasonix();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "reasonix"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "reasonix",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let plan = plugins
        .plan_install(&id("fstack"), PluginAgent::Reasonix)
        .unwrap();
    assert_eq!(
        plan.commands,
        ["reasonix plugin install https://github.com/mastro993/fstack --yes"]
    );
    let change = |name: &str, action, confirmed| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Reasonix,
        action,
        confirmed,
    };
    let update = change("frontend-design", PluginAction::Update, None);
    assert_eq!(
        plugins
            .change(&installers, &update, &world.log())
            .unwrap_err()
            .message,
        "Reasonix's installer can't do this."
    );
    for change in [
        change("fstack", PluginAction::Install, Some(plan)),
        change("frontend-design", PluginAction::Uninstall, None),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin install https://github.com/mastro993/fstack --yes",
            "plugin remove frontend-design --yes",
        ]
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}
