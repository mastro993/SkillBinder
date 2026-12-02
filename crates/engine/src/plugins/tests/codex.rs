//! Codex's row, read from records shaped as Codex 0.172.0 writes them.

use super::*;

impl World {
    /// Codex's records: it knows `fedemas`, not `claude-plugins-official`, and has `fstack` from
    /// `fedemas` at 0.8.0.
    pub(super) fn codex(&self) {
        let home = self.home().join(".codex");
        let fstack = home.join("plugins/cache/fedemas/fstack/0.8.0");
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        write(
            &home.join(".tmp/marketplaces/fedemas/.claude-plugin/marketplace.json"),
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]}).to_string(),
        );
        write(
            &home.join("config.toml"),
            "model = \"gpt-5\"\n\n[marketplaces.fedemas]\nsource_type = \"git\"\n\
             source = \"https://github.com/mastro993/fstack.git\"\n\n\
             [plugins.\"fstack@fedemas\"]\nenabled = true\n",
        );
    }

    pub(super) fn codex_config(&self) -> PathBuf {
        self.home().join(".codex/config.toml")
    }
}

#[test]
fn codexs_install_lists_beside_claude_codes_and_never_shows_update() {
    let world = World::new();
    world.codex();
    let found = world.read(&["claude-code", "codex"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let fstack = plugin(&found, "fstack");
    assert_eq!(
        fstack.installs[1],
        PluginInstall {
            agent: PluginAgent::Codex,
            version: Some("0.8.0".into()),
            off: false,
        }
    );
    assert_eq!(fstack.skills.len(), 10);
    // Check 9: Codex's installer has no per-plugin update (A8).
    assert!(!fstack.behind(PluginAgent::Codex));
    assert_eq!(
        found.marketplaces[&PluginAgent::Codex],
        BTreeMap::from([(
            "fedemas".to_owned(),
            Some("https://github.com/mastro993/fstack.git".to_owned())
        )])
    );
}

#[test]
fn a_codex_plugin_turned_off_is_off() {
    let world = World::new();
    world.codex();
    let config = fs::read_to_string(world.codex_config()).unwrap();
    write(
        &world.codex_config(),
        config.replace("enabled = true", "enabled = false"),
    );
    let found = world.read(&["codex"]);
    assert!(plugin(&found, "fstack").installs[0].off);
}

#[test]
fn codex_home_moves_its_records_and_bad_toml_is_its_error() {
    let mut world = World::new();
    world.codex();
    let moved = world.root.path().join("codex");
    fs::rename(world.home().join(".codex"), &moved).unwrap();
    assert!(world.read(&["codex"]).plugins.is_empty());
    world
        .environment
        .insert("CODEX_HOME".into(), moved.display().to_string());
    assert_eq!(world.read(&["codex"]).plugins.len(), 1);
    write(&moved.join("config.toml"), "[plugins.\"fstack@fedemas\"\n");
    let found = world.read(&["codex"]);
    let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::Codex]);
}

#[test]
fn codexs_version_is_its_highest_release_folder() {
    let world = World::new();
    world.codex();
    let cache = world.home().join(".codex/plugins/cache/fedemas/fstack");
    skill(&cache.join("0.10.0/skills"), "newer");
    let found = world.read(&["codex"]);
    let fstack = plugin(&found, "fstack");
    assert_eq!(fstack.installs[0].version.as_deref(), Some("0.10.0"));
    assert_eq!(fstack.skills.len(), 1, "the newest folder's skills");
}
