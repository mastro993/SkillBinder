//! Pi's row, read from records shaped as Pi 1.7.0 writes them, and its commands against a fake
//! `pi` that records its arguments.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

/// Claude Code and Pi.
const BOTH: [&str; 2] = ["claude-code", "pi"];

impl World {
    /// Pi's folder: `fstack` from its repository at 0.8.0, a release behind Claude Code's, and the
    /// npm package `@northwind/pi-tools` with its resources filtered.
    pub(super) fn pi(&self) {
        let pi = self.home().join(".pi/agent");
        let fstack = pi.join("git/github.com/mastro993/fstack");
        write(
            &fstack.join(".claude-plugin/plugin.json"),
            json!({"name": "fstack", "version": "0.8.0"}).to_string(),
        );
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        let tools = pi.join("npm/node_modules/@northwind/pi-tools");
        write(
            &tools.join("package.json"),
            json!({"name": "@northwind/pi-tools", "version": "1.0.0",
                "description": "Lint and format from Pi.", "pi": {"skills": ["./skills"]}})
            .to_string(),
        );
        skill(&tools.join("skills"), "lint");
        self.pi_packages(&[
            json!("git:github.com/mastro993/fstack"),
            json!({"source": "npm:@northwind/pi-tools@1.0.0", "prompts": []}),
        ]);
    }

    /// Writes Pi's `settings.json` with `packages`.
    pub(super) fn pi_packages(&self, packages: &[serde_json::Value]) {
        write(
            &self.pi_settings(),
            json!({"defaultProvider": "anthropic", "packages": packages}).to_string(),
        );
    }

    pub(super) fn pi_settings(&self) -> PathBuf {
        self.home().join(".pi/agent/settings.json")
    }
}

#[test]
fn fstack_from_fedemas_and_from_its_repository_in_pi_is_one_plugin() {
    let world = World::new();
    world.pi();
    let found = world.read(&BOTH);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    // Check 15: one row with both agents' installs (A5).
    let fstack = plugin(&found, "fstack");
    let installs: Vec<_> = fstack
        .installs
        .iter()
        .map(|install| (install.agent, install.version.as_deref(), install.off))
        .collect();
    assert_eq!(
        installs,
        [
            (PluginAgent::ClaudeCode, Some("0.9.0"), false),
            (PluginAgent::Pi, Some("0.8.0"), false),
        ]
    );
    assert!(fstack.behind(PluginAgent::Pi));
    let keys = &found.files[&fstack.id].keys;
    assert_eq!(keys[&PluginAgent::Pi], "git:github.com/mastro993/fstack");
    let tools = plugin(&found, "@northwind/pi-tools");
    assert_eq!(
        tools.source,
        PluginSource::Npm("@northwind/pi-tools".into())
    );
    assert_eq!(tools.description, "Lint and format from Pi.");
    assert_eq!(tools.installs[0].version.as_deref(), Some("1.0.0"));
    assert_eq!(tools.skills[0].slug, "lint");
    let keys = &found.files[&tools.id].keys;
    assert_eq!(keys[&PluginAgent::Pi], "npm:@northwind/pi-tools@1.0.0");
}

#[test]
fn a_malformed_package_entry_is_pis_error() {
    let world = World::new();
    world.pi_packages(&[json!(42)]);
    let found = world.read(&BOTH);
    assert_eq!(found.errors.len(), 1);
    assert_eq!(found.errors[0].0, PluginAgent::Pi);
    assert!(plugin(&found, "fstack").install(PluginAgent::Pi).is_none());
}

#[test]
fn pi_cant_use_a_plugin_in_a_folder_of_a_repository_or_without_a_location() {
    let world = World::new();
    world.pi();
    world.copilot(false);
    let (plugins, ..) = setup_for(&world, &["claude-code", "github-copilot", "pi"]);
    let current = plugins.current().unwrap();
    // Check 17: frontend-design lives in a folder of claude-plugins-official (P9).
    let frontend = plugin_named(&current, "frontend-design");
    assert_eq!(frontend.cant_use, [PluginAgent::Pi]);
    assert!(frontend.no_source.is_empty());
    let error = plugins
        .plan_install(&frontend.id, PluginAgent::Pi)
        .unwrap_err();
    assert_eq!(error.message, "Pi can't use this plugin.");
    // Copilot records no location for a plugin from its marketplace's own repository.
    let radar = plugin_named(&current, "agent-radar");
    assert_eq!(radar.cant_use, [PluginAgent::Pi]);
    // A local plugin has no source at all (A2).
    assert_eq!(
        plugin_named(&current, "notes").no_source,
        [PluginAgent::GitHubCopilot, PluginAgent::Pi]
    );
    // Claude Code takes neither from a repository nor an npm package without a Claude manifest.
    let tools = plugin_named(&current, "@northwind/pi-tools");
    assert_eq!(
        tools.cant_use,
        [PluginAgent::ClaudeCode, PluginAgent::GitHubCopilot]
    );
}

#[cfg(unix)]
#[test]
fn install_into_pi_runs_pi_install_from_the_plugins_own_repository() {
    let world = World::new();
    world.pi();
    let (plugins, installers, bin) = setup_for(&world, &BOTH);
    let matt = plugin_named(&plugins.current().unwrap(), "mattpocock-skills")
        .id
        .clone();

    // Check 16: the plugin's own repository, not its marketplace's.
    let plan = plugins.plan_install(&matt, PluginAgent::Pi).unwrap();
    assert_eq!(
        plan,
        PluginInstallPlan {
            source: "github.com/mattpocock/skills".into(),
            skills: 1,
            hooks: 0,
            mcp_servers: 0,
            marketplace: None,
            commands: vec!["pi install git:github.com/mattpocock/skills".into()],
        }
    );
    let checkout = world
        .home()
        .join(".pi/agent/git/github.com/mattpocock/skills");
    let next = world.root.path().join("next.json");
    write(
        &next,
        json!({"defaultProvider": "anthropic", "packages": [
            "git:github.com/mastro993/fstack",
            {"source": "npm:@northwind/pi-tools@1.0.0", "prompts": []},
            "git:github.com/mattpocock/skills",
        ]})
        .to_string(),
    );
    let package = json!({"name": "mattpocock-skills", "version": "1.3.2"}).to_string();
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "pi",
        &format!(
            "echo \"$*\" >> '{calls}'\nmkdir -p '{checkout}/skills/grill-me'\n\
             echo '{package}' > '{checkout}/package.json'\n\
             echo '# grill-me' > '{checkout}/skills/grill-me/SKILL.md'\n\
             cp '{next}' '{settings}'\nexit 0",
            calls = calls.display(),
            checkout = checkout.display(),
            next = next.display(),
            settings = world.pi_settings().display(),
        ),
    );
    let before = tree(&world.home());

    let change = PluginChange {
        plugin: matt.clone(),
        agent: PluginAgent::Pi,
        action: PluginAction::Install,
        confirmed: Some(plan),
    };
    plugins.change(&installers, &change, &world.log()).unwrap();
    assert_eq!(
        fs::read_to_string(&calls).unwrap(),
        "install git:github.com/mattpocock/skills\n"
    );
    // Check 21: only what the installer wrote changed.
    let after = tree(&world.home());
    let changed: Vec<_> = after
        .iter()
        .filter(|(path, bytes)| before.get(*path) != Some(bytes))
        .map(|(path, _)| path.clone())
        .collect();
    let mut written = vec![
        world.pi_settings(),
        checkout.join("package.json"),
        checkout.join("skills/grill-me/SKILL.md"),
    ];
    written.sort();
    assert_eq!(changed, written);
    assert!(before.keys().all(|path| after.contains_key(path)));
    // Pi's row reads its version on the next read, on the same row as Claude Code's (A5).
    world.refresh(&plugins, &BOTH);
    let current = plugins.current().unwrap();
    let matt = plugin_named(&current, "mattpocock-skills");
    assert_eq!(
        matt.install(PluginAgent::Pi).unwrap().version.as_deref(),
        Some("1.3.2")
    );
    assert!(matt.install(PluginAgent::ClaudeCode).is_some());
}

#[cfg(unix)]
#[test]
fn update_and_remove_take_pis_source_as_written() {
    let world = World::new();
    world.pi();
    let (plugins, installers, bin) = setup_for(&world, &BOTH);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "pi",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let current = plugins.current().unwrap();
    for (name, action) in [
        ("fstack", PluginAction::Update),
        ("@northwind/pi-tools", PluginAction::Uninstall),
    ] {
        let change = PluginChange {
            plugin: plugin_named(&current, name).id.clone(),
            agent: PluginAgent::Pi,
            action,
            confirmed: None,
        };
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    // Check 18: Pi's own commands; check 21: nothing else written.
    assert_eq!(
        fs::read_to_string(&calls).unwrap(),
        "update git:github.com/mastro993/fstack\nremove npm:@northwind/pi-tools@1.0.0\n"
    );
    assert_eq!(tree(&world.home()), before);
}

#[test]
fn reading_pi_and_gemini_cli_leaves_their_folders_byte_identical() {
    let world = World::new();
    world.pi();
    world.gemini();
    let before = tree(&world.home());
    let plugins = Plugins::default();
    world.refresh(&plugins, &["claude-code", "pi", "gemini-cli"]);
    let current = plugins.current().unwrap();
    assert!(current.errors.is_empty(), "{:?}", current.errors);
    for plugin in current.plugins {
        let _ = plugins.readme(&plugin.id).unwrap();
        for skill in &plugin.skills {
            let _ = plugins.skill_md(&plugin.id, &skill.slug).unwrap();
        }
    }
    assert_eq!(tree(&world.home()), before);
}

#[test]
fn a_pinned_source_never_shows_update() {
    let world = World::new();
    world.pi();
    world.pi_packages(&[
        json!("git:github.com/mastro993/fstack@v0.8.0"),
        json!("npm:@northwind/pi-tools@1.0.0"),
    ]);
    let found = world.read(&BOTH);
    // Pi's update doesn't move a ref, so the release behind Claude Code's offers no Update (A10).
    let fstack = plugin(&found, "fstack");
    assert_eq!(fstack.pinned, [PluginAgent::Pi]);
    assert!(!fstack.behind(PluginAgent::Pi));
    let tools = plugin(&found, "@northwind/pi-tools");
    assert_eq!(tools.pinned, [PluginAgent::Pi]);
    world.pi_packages(&[json!("npm:@northwind/pi-tools")]);
    let found = world.read(&BOTH);
    assert!(plugin(&found, "@northwind/pi-tools").pinned.is_empty());
}

#[test]
fn a_pi_only_repository_links_to_its_own_host() {
    let world = World::new();
    world.pi();
    let found = world.read(&BOTH);
    let fstack = plugin(&found, "fstack");
    let repository = fstack.source.repository().unwrap();
    assert_eq!(
        repository_url(repository),
        "https://github.com/mastro993/fstack"
    );
    let pi_only = world.read(&["pi"]);
    let repository = plugin(&pi_only, "fstack").source.repository().unwrap();
    assert_eq!(
        repository_url(repository),
        "https://github.com/mastro993/fstack"
    );
}
