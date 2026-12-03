//! Grok Build's row, read from records shaped as Grok 1.0.98 writes them.

#[cfg(unix)]
use super::commands::{setup_for, stub};
use super::*;

impl World {
    /// Grok's records: it knows `claude-plugins-official`, has `frontend-design` from it copied
    /// out of the marketplace's clone, and `pstack` fetched from its own repository through the
    /// xAI marketplace, turned off.
    pub(super) fn grok(&self) {
        let home = self.home().join(".grok");
        let installed = home.join("installed-plugins");
        let frontend = installed.join("frontend-design-a187e751");
        write(
            &frontend.join(".claude-plugin/plugin.json"),
            json!({"name": "frontend-design", "version": "1.1.1"}).to_string(),
        );
        skill(&frontend.join("skills"), "frontend-design");
        let pstack = installed.join("plugins-git-pstack-87940968");
        skill(&pstack.join("pstack/skills"), "pstack");
        write(
            &installed.join("registry.json"),
            json!({"version": 1, "repos": {
                "frontend-design-a187e751": {
                    "kind": {"type": "Local", "source_path":
                        home.join("marketplace-cache/783232b622f8182e/plugins/frontend-design")},
                    "installed_at": "2026-12-02T10:43:42.761448+00:00",
                    "path": frontend,
                    "plugins": {"frontend-design": {"version": "1.1.1"}},
                    "marketplace": {
                        "source_url_or_path":
                            "https://github.com/anthropics/claude-plugins-official.git",
                        "source_display_name": "claude-plugins-official",
                        "plugin_subdir": "plugins/frontend-design",
                    },
                },
                "plugins-git-pstack-87940968": {
                    "kind": {"type": "Git", "url": "https://github.com/cursor/plugins.git",
                        "git_ref": "2b8ae2ee306f823d54879d3da7f8496b73c31d5d",
                        "commit": "2b8ae2ee306f823d54879d3da7f8496b73c31d5d",
                        "subdir": "pstack"},
                    "path": pstack,
                    "plugins": {"pstack": {"subdir": "pstack"}},
                    "marketplace": {
                        "source_url_or_path": "https://github.com/xai-org/plugin-marketplace.git",
                        "source_display_name": "xAI Official",
                        "plugin_subdir": "pstack",
                    },
                },
            }})
            .to_string(),
        );
        write(
            &home.join("config.toml"),
            "[[marketplace.sources]]\nname = \"xAI Official\"\n\
             git = \"https://github.com/xai-org/plugin-marketplace.git\"\n\n\
             [[marketplace.sources]]\nname = \"claude-plugins-official\"\n\
             git = \"https://github.com/anthropics/claude-plugins-official.git\"\n\n\
             [[marketplace.sources]]\nname = \"Local Dev\"\npath = \"~/dev/plugins\"\n\n\
             [plugins]\nenabled = [\"frontend-design\", \"pstack\"]\ndisabled = [\"pstack\"]\n",
        );
    }
}

#[test]
fn groks_installs_list_beside_claude_codes_with_their_own_locations() {
    let world = World::new();
    world.grok();
    let found = world.read(&["claude-code", "grok"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    // Grok's copy of frontend-design lives where Claude Code's marketplace says it does.
    let frontend = plugin(&found, "frontend-design");
    assert_eq!(
        frontend.install(PluginAgent::Grok),
        Some(&PluginInstall {
            agent: PluginAgent::Grok,
            version: Some("1.1.1".into()),
            off: false,
        })
    );
    assert_eq!(frontend.installs.len(), 2);
    assert_eq!(
        found.files[&frontend.id].keys[&PluginAgent::Grok],
        "frontend-design"
    );
    let pstack = plugin(&found, "pstack");
    assert_eq!(
        pstack.source,
        PluginSource::Marketplace {
            name: "xAI Official".into(),
            // Grok's own marketplace, which no other agent can add.
            repository: None,
            plugin: Some(PluginLocation {
                repository: "https://github.com/cursor/plugins.git".into(),
                path: Some("pstack".into()),
                git_ref: None,
            }),
        }
    );
    // Listed in `disabled` as well as `enabled`, Grok leaves it off.
    assert!(pstack.installs[0].off);
    assert_eq!(pstack.skills[0].slug, "pstack");
    let known = &found.marketplaces[&PluginAgent::Grok];
    assert_eq!(
        known["claude-plugins-official"].as_deref(),
        Some("https://github.com/anthropics/claude-plugins-official.git")
    );
    assert_eq!(known["Local Dev"], None);
    assert_eq!(known["xAI Official"], None);
    // So no other agent can install pstack (A2).
    assert_eq!(pstack.no_source, [PluginAgent::ClaudeCode]);
}

#[test]
fn a_plugin_grok_does_not_enable_is_off() {
    let world = World::new();
    world.grok();
    write(
        &world.home().join(".grok/config.toml"),
        "[plugins]\nenabled = [\"user/a1b2c3d4/pstack\"]\n",
    );
    let found = world.read(&["grok"]);
    assert!(plugin(&found, "frontend-design").installs[0].off);
    // A full ID names the plugin too.
    assert!(!plugin(&found, "pstack").installs[0].off);
}

#[test]
fn grok_home_moves_its_records_and_a_malformed_registry_is_its_error() {
    let mut world = World::new();
    world.grok();
    let moved = world.root.path().join("grok");
    fs::rename(world.home().join(".grok"), &moved).unwrap();
    assert!(world.read(&["grok"]).plugins.is_empty());
    world
        .environment
        .insert("GROK_HOME".into(), moved.display().to_string());
    assert_eq!(world.read(&["grok"]).plugins.len(), 2);
    write(
        &moved.join("installed-plugins/registry.json"),
        "{\"repos\": ",
    );
    let found = world.read(&["claude-code", "grok"]);
    let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::Grok]);
}

#[cfg(unix)]
#[test]
fn grok_installs_by_marketplace_trusting_it_and_updates_and_uninstalls_by_name() {
    let world = World::new();
    world.grok();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "grok"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "grok",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let current = plugins.current().unwrap();
    let id = |name: &str| plugin_named(&current, name).id.clone();
    let change = |name: &str, action| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Grok,
        action,
        confirmed: None,
    };
    // Grok knows fstack's marketplace from no record, so it adds fedemas first.
    let plan = plugins
        .plan_install(&id("fstack"), PluginAgent::Grok)
        .unwrap();
    assert_eq!(
        plan.commands,
        [
            "grok plugin marketplace add mastro993/fstack",
            "grok plugin install fstack@fedemas --trust",
        ]
    );
    let install = PluginChange {
        confirmed: Some(plan),
        ..change("fstack", PluginAction::Install)
    };
    plugins.change(&installers, &install, &world.log()).unwrap();
    plugins
        .change(
            &installers,
            &change("frontend-design", PluginAction::Update),
            &world.log(),
        )
        .unwrap();
    plugins
        .change(
            &installers,
            &change("pstack", PluginAction::Uninstall),
            &world.log(),
        )
        .unwrap();
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin marketplace add mastro993/fstack",
            "plugin install fstack@fedemas --trust",
            "plugin update frontend-design",
            "plugin uninstall pstack --confirm",
        ]
    );
    // Check 21: reading and running a fake installer that writes nothing change nothing.
    assert_eq!(tree(&world.home()), before);
}
