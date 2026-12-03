//! Goose's row, read from records shaped as Goose 1.61.1 writes them, and its commands against a
//! fake `goose`.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Goose's plugins under `root`: `code-review`, a Gemini extension from its repository, and
    /// `notes`, an Agent Plugins package from a folder, turned off in `settings.json`.
    pub(super) fn goose(&self, root: &Path) {
        let plugins = root.join(".agents/plugins");
        let review = plugins.join("code-review");
        write(
            &review.join("gemini-extension.json"),
            json!({"name": "code-review", "version": "0.1.0",
                "description": "Reviews the code changes on your branch."})
            .to_string(),
        );
        write(
            &review.join(".goose-plugin-install.json"),
            json!({"source": "https://github.com/gemini-cli-extensions/code-review",
                "source_type": "git", "format": "gemini", "auto_update": false,
                "last_update_check": null})
            .to_string(),
        );
        skill(&review.join("skills"), "code-review-commons");
        let notes = plugins.join("notes");
        write(
            &notes.join("plugin.json"),
            json!({"name": "notes", "version": "1.0.0"}).to_string(),
        );
        write(
            &notes.join(".goose-plugin-install.json"),
            json!({"source": "/work/notes", "source_type": "local", "format": "open-plugins"})
                .to_string(),
        );
        // A folder with neither a record nor a manifest is not a plugin.
        write(&plugins.join("leftover/notes.txt"), "draft");
        write(
            &root.join(".config/goose/settings.json"),
            json!({"disabledPlugins": ["notes"]}).to_string(),
        );
    }
}

#[test]
fn goose_lists_its_plugins_with_their_repository_and_off() {
    let world = World::new();
    world.goose(&world.home());
    let found = world.read(&["goose"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let names: Vec<_> = found.plugins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["code-review", "notes"]);
    let review = plugin(&found, "code-review");
    assert_eq!(
        review.source.repository(),
        Some("github.com/gemini-cli-extensions/code-review")
    );
    assert_eq!(
        review.installs,
        [PluginInstall {
            agent: PluginAgent::Goose,
            version: Some("0.1.0".into()),
            off: false,
        }]
    );
    assert_eq!(review.skills[0].slug, "code-review-commons");
    let notes = plugin(&found, "notes");
    assert_eq!(notes.source, PluginSource::Local);
    assert!(notes.installs[0].off);
}

#[test]
fn gooses_config_turns_a_plugin_off_by_its_folder() {
    let mut world = World::new();
    world.goose(&world.home());
    // Goose's config folder: Windows' app strategy on Windows, XDG's elsewhere.
    let (variable, file) = if cfg!(windows) {
        ("APPDATA", "Block/goose/config/config.yaml")
    } else {
        ("XDG_CONFIG_HOME", "goose/config.yaml")
    };
    let config = world.root.path().join("config-home");
    let folder = world
        .home()
        .join(".agents")
        .join("plugins")
        .join("code-review");
    write(
        &config.join(file),
        // Quoted, as Goose writes a Windows folder's backslashes.
        format!(
            "GOOSE_PROVIDER: openai\nplugins:\n  '{}':\n    enabled: false\n",
            folder.display()
        ),
    );
    assert!(!plugin(&world.read(&["goose"]), "code-review").installs[0].off);
    world
        .environment
        .insert(variable.into(), config.display().to_string());
    assert!(plugin(&world.read(&["goose"]), "code-review").installs[0].off);
}

#[test]
fn goose_path_root_moves_its_plugins_and_settings() {
    let mut world = World::new();
    let root = world.root.path().join("goose-root");
    world.goose(&root);
    assert!(world.read(&["goose"]).plugins.is_empty());
    world
        .environment
        .insert("GOOSE_PATH_ROOT".into(), root.display().to_string());
    let found = world.read(&["goose"]);
    assert_eq!(found.plugins.len(), 2);
    assert!(plugin(&found, "notes").installs[0].off);
}

#[test]
fn goose_and_gemini_cli_install_each_others_extensions() {
    let world = World::new();
    world.goose(&world.home());
    world.gemini();
    let (plugins, ..) = setup_for(&world, &["claude-code", "gemini-cli", "goose"]);
    let current = plugins.current().unwrap();
    let plan = |name: &str, agent| {
        plugins
            .plan_install(&plugin_named(&current, name).id, agent)
            .unwrap()
            .commands
    };
    assert_eq!(
        plan("northwind-review", PluginAgent::Goose),
        ["goose plugin install https://github.com/northwind/review-extension"]
    );
    assert_eq!(
        plan("code-review", PluginAgent::GeminiCli),
        [
            "gemini extensions install https://github.com/gemini-cli-extensions/code-review \
             --consent --skip-settings"
        ]
    );
    // fstack is a Claude Code plugin with no Agent Plugins manifest (P9).
    assert!(
        plugin_named(&current, "fstack")
            .cant_use
            .contains(&PluginAgent::Goose)
    );
}

#[cfg(unix)]
#[test]
fn goose_updates_by_name_and_has_no_uninstall() {
    let world = World::new();
    world.goose(&world.home());
    world.gemini();
    let (plugins, installers, bin) = setup_for(&world, &["gemini-cli", "goose"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "goose",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let id = |name: &str| plugin_named(&plugins.current().unwrap(), name).id.clone();
    let plan = plugins
        .plan_install(&id("northwind-review"), PluginAgent::Goose)
        .unwrap();
    let change = |name: &str, action, confirmed| PluginChange {
        plugin: id(name),
        agent: PluginAgent::Goose,
        action,
        confirmed,
    };
    let uninstall = change("code-review", PluginAction::Uninstall, None);
    assert_eq!(
        plugins
            .change(&installers, &uninstall, &world.log())
            .unwrap_err()
            .message,
        "Goose's installer can't do this."
    );
    for change in [
        change("northwind-review", PluginAction::Install, Some(plan)),
        change("code-review", PluginAction::Update, None),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "plugin install https://github.com/northwind/review-extension",
            "plugin update code-review",
        ]
    );
    // Check 21: the fake wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
}
