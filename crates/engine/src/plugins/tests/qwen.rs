//! Qwen Code's row, read from records shaped as Qwen Code 0.29.2 writes them.

use super::super::install_from::{InstallFrom, Source};
#[cfg(unix)]
use super::commands::{setup_for, stub};
use super::*;

impl World {
    /// Qwen Code's extensions: `frontend-design` converted from `claude-plugins-official` and
    /// turned off, and `gemini-tools` straight from its repository. It knows `northwind`.
    pub(super) fn qwen(&self) {
        let extensions = self.home().join(".qwen/extensions");
        let frontend = extensions.join("frontend-design");
        write(
            &frontend.join("qwen-extension.json"),
            json!({"name": "frontend-design", "version": "1.1.1",
                "description": "Create distinctive interfaces."})
            .to_string(),
        );
        write(
            &frontend.join(".claude-plugin/plugin.json"),
            json!({"name": "frontend-design", "version": "1.1.1"}).to_string(),
        );
        skill(&frontend.join("skills"), "frontend-design");
        write(
            &frontend.join(".qwen-extension-install.json"),
            json!({
                "source": "https://github.com/anthropics/claude-plugins-official",
                "type": "git",
                "pluginName": "frontend-design",
                "originSource": "Claude",
                "marketplaceConfig": {"name": "claude-plugins-official", "plugins": [
                    {"name": "frontend-design", "source": "./plugins/frontend-design"},
                ]},
            })
            .to_string(),
        );
        let gemini = extensions.join("gemini-tools");
        write(
            &gemini.join("qwen-extension.json"),
            json!({"name": "gemini-tools", "version": "0.3.0"}).to_string(),
        );
        write(
            &gemini.join(".qwen-extension-install.json"),
            json!({"source": "https://github.com/acme/gemini-tools", "type": "git",
                "originSource": "Gemini"})
            .to_string(),
        );
        write(
            &extensions.join("extension-enablement.json"),
            json!({
                "frontend-design": {"overrides": [format!("!{}/*", self.home().display())]},
                "gemini-tools": {"overrides": ["!/*", format!("{}/*", self.home().display())]},
            })
            .to_string(),
        );
        write(
            &extensions.join("marketplaces.json"),
            json!([
                {"name": "northwind", "source": "northwind/agent-plugins", "type": "github",
                    "addedAt": "2026-11-20T10:00:00.000Z"},
                {"name": "scratch", "source": "/work/plugins", "type": "local"},
            ])
            .to_string(),
        );
    }
}

#[test]
fn qwens_extensions_list_beside_claude_codes_plugins() {
    let world = World::new();
    world.qwen();
    let found = world.read(&["claude-code", "qwen-code"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let frontend = plugin(&found, "frontend-design");
    assert_eq!(
        frontend.install(PluginAgent::QwenCode),
        Some(&PluginInstall {
            agent: PluginAgent::QwenCode,
            version: Some("1.1.1".into()),
            off: true,
        })
    );
    assert_eq!(frontend.installs.len(), 2);
    let gemini = plugin(&found, "gemini-tools");
    assert_eq!(
        gemini.source,
        PluginSource::Git(PluginLocation {
            repository: "https://github.com/acme/gemini-tools".into(),
            path: None,
            git_ref: None,
        })
    );
    // The home rule after "!/*" turns it back on.
    assert!(!gemini.installs[0].off);
    assert_eq!(gemini.description, "");
    let known = &found.marketplaces[&PluginAgent::QwenCode];
    assert_eq!(
        known["northwind"].as_deref(),
        Some("northwind/agent-plugins")
    );
    assert_eq!(known["scratch"], None);
}

#[test]
fn qwen_home_moves_its_records_and_a_malformed_install_record_is_its_error() {
    let mut world = World::new();
    world.qwen();
    let moved = world.root.path().join("qwen");
    fs::rename(world.home().join(".qwen"), &moved).unwrap();
    assert!(world.read(&["qwen-code"]).plugins.is_empty());
    world
        .environment
        .insert("QWEN_HOME".into(), moved.display().to_string());
    assert_eq!(world.read(&["qwen-code"]).plugins.len(), 2);
    write(
        &moved.join("extensions/gemini-tools/.qwen-extension-install.json"),
        "{\"source\": ",
    );
    let found = world.read(&["claude-code", "qwen-code"]);
    let agents: Vec<PluginAgent> = found.errors.iter().map(|(agent, _)| *agent).collect();
    assert_eq!(agents, [PluginAgent::QwenCode]);
}

#[cfg(unix)]
#[test]
fn qwen_installs_from_the_marketplaces_repository_and_changes_extensions_by_name() {
    let world = World::new();
    world.qwen();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "qwen-code"]);
    let manifest = world
        .home()
        .join(".qwen/extensions/gemini-tools/qwen-extension.json");
    let updated = json!({"name": "gemini-tools", "version": "0.4.0"}).to_string();
    let next = world.root.path().join("next.json");
    write(&next, &updated);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "qwen",
        &format!(
            "echo \"$*\" >> '{}'\n[ \"$2\" = update ] && cp '{}' '{}'\nexit 0",
            calls.display(),
            next.display(),
            manifest.display()
        ),
    );
    let mut expected = tree(&world.home());
    expected.insert(manifest, updated.into_bytes());
    let current = plugins.current().unwrap();
    let id = |name: &str| plugin_named(&current, name).id.clone();
    let change = |name: &str, action| PluginChange {
        plugin: id(name),
        agent: PluginAgent::QwenCode,
        action,
        confirmed: None,
    };
    // Qwen Code reads the marketplace from its repository, so nothing is added first.
    let plan = plugins
        .plan_install(&id("fstack"), PluginAgent::QwenCode)
        .unwrap();
    assert_eq!(plan.marketplace, None);
    assert_eq!(
        plan.commands,
        ["qwen extensions install mastro993/fstack:fstack --consent"]
    );
    let install = PluginChange {
        confirmed: Some(plan),
        ..change("fstack", PluginAction::Install)
    };
    let log = world.log();
    plugins.change(&installers, &install, &log).unwrap();
    let update = change("gemini-tools", PluginAction::Update);
    plugins.change(&installers, &update, &log).unwrap();
    let uninstall = change("frontend-design", PluginAction::Uninstall);
    plugins.change(&installers, &uninstall, &log).unwrap();
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "extensions install mastro993/fstack:fstack --consent",
            "extensions update gemini-tools",
            "extensions uninstall frontend-design",
        ]
    );
    // Check 21: only what the installer wrote changed.
    assert_eq!(tree(&world.home()), expected);
}

#[test]
fn qwen_installs_from_a_github_repository_written_as_owner_and_repo() {
    for (repository, expected) in [
        ("mastro993/fstack", Some("mastro993/fstack")),
        (
            "https://github.com/anthropics/claude-plugins-official.git",
            Some("anthropics/claude-plugins-official"),
        ),
        (
            "git@github.com:acme/agent-plugins.git",
            Some("acme/agent-plugins"),
        ),
        ("https://gitlab.com/acme/agent-plugins.git", None),
        ("https://github.com/acme/agent-plugins/tree/main", None),
    ] {
        assert_eq!(
            super::super::qwen::repository(repository).as_deref(),
            expected
        );
    }
}

#[test]
fn qwen_skips_a_marketplace_off_github_for_one_on_it() {
    let mirror = "https://git.example.com/acme/plugins.git";
    let markets = [
        ("mirror".to_owned(), Some(mirror.to_owned())),
        ("fedemas".to_owned(), Some("mastro993/fstack".to_owned())),
    ];
    let qwen_knows = |known: &[(&str, Option<&str>)]| {
        BTreeMap::from([(
            PluginAgent::QwenCode,
            known
                .iter()
                .map(|(name, repository)| ((*name).to_owned(), repository.map(str::to_owned)))
                .collect(),
        )])
    };
    let files = Files {
        markets: markets.to_vec(),
        ..Files::default()
    };
    let from = |known| {
        super::super::install_from::install_from(&files, PluginAgent::QwenCode, &known).unwrap()
    };
    let fedemas = InstallFrom::Source(Source::Marketplace {
        name: "fedemas".to_owned(),
        called: "mastro993/fstack".to_owned(),
        step: None,
    });
    assert_eq!(from(qwen_knows(&[])), fedemas);
    // A marketplace Qwen Code knows but can't read doesn't stop it from another.
    assert_eq!(from(qwen_knows(&[("mirror", Some(mirror))])), fedemas);
}

/// Qwen Code 0.29.2's `extensions update` exits 0 when it fails, saying the extension is up to
/// date when it couldn't check its source, so an update counts once the version moved.
#[cfg(unix)]
#[test]
fn a_qwen_update_that_leaves_the_version_fails() {
    let world = World::new();
    world.qwen();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "qwen-code"]);
    stub(
        &bin,
        "qwen",
        "echo 'Extension \"gemini-tools\" is already up to date.'\nexit 0",
    );
    let update = PluginChange {
        plugin: plugin_named(&plugins.current().unwrap(), "gemini-tools")
            .id
            .clone(),
        agent: PluginAgent::QwenCode,
        action: PluginAction::Update,
        confirmed: None,
    };
    let error = plugins
        .change(&installers, &update, &world.log())
        .unwrap_err();
    assert_eq!(error.message, "Qwen Code didn't update gemini-tools.");
}
