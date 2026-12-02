//! Gemini CLI's row, read from records shaped as Gemini CLI 0.72.0 writes them, and its commands
//! against a fake `gemini` that records its arguments.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

impl World {
    /// Gemini CLI's extensions: `northwind-review` from its repository, and `scratch` from a
    /// folder, turned off at user scope.
    pub(super) fn gemini(&self) {
        let extensions = self.home().join(".gemini/extensions");
        let review = extensions.join("northwind-review");
        write(
            &review.join("gemini-extension.json"),
            json!({"name": "northwind-review", "version": "1.2.0",
                "description": "Review checklists for Northwind services."})
            .to_string(),
        );
        write(
            &review.join(".gemini-extension-install.json"),
            json!({"source": "https://github.com/northwind/review-extension", "type": "git"})
                .to_string(),
        );
        skill(&review.join("skills"), "review-checklist");
        let scratch = extensions.join("scratch");
        write(
            &scratch.join("gemini-extension.json"),
            json!({"name": "scratch", "version": "0.1.0"}).to_string(),
        );
        write(
            &scratch.join(".gemini-extension-install.json"),
            json!({"source": "/work/scratch", "type": "link"}).to_string(),
        );
        // A folder without a manifest is not an extension.
        write(&extensions.join("leftover/notes.txt"), "draft");
        let home = self.home().to_string_lossy().into_owned();
        write(
            &extensions.join("extension-enablement.json"),
            json!({"scratch": {"overrides": [format!("!{home}/*")]},
                "northwind-review": {"overrides": [format!("{home}/*"), format!("!{home}/work/app/")]}})
            .to_string(),
        );
    }
}

#[test]
fn gemini_extensions_list_with_their_repository_version_and_off() {
    let world = World::new();
    world.gemini();
    let found = world.read(&["gemini-cli"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let names: Vec<_> = found.plugins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["northwind-review", "scratch"]);
    let review = plugin(&found, "northwind-review");
    assert_eq!(
        review.source.repository(),
        Some("https://github.com/northwind/review-extension")
    );
    assert_eq!(
        review.description,
        "Review checklists for Northwind services."
    );
    assert_eq!(review.skills[0].slug, "review-checklist");
    assert_eq!(
        review.installs,
        [PluginInstall {
            agent: PluginAgent::GeminiCli,
            version: Some("1.2.0".into()),
            off: false,
        }]
    );
    let scratch = plugin(&found, "scratch");
    assert_eq!(scratch.source, PluginSource::Local);
    assert!(scratch.installs[0].off);
    let keys = &found.files[&review.id].keys;
    assert_eq!(keys[&PluginAgent::GeminiCli], "northwind-review");
}

#[test]
fn gemini_cli_and_claude_code_cant_use_each_others_plugins() {
    let world = World::new();
    world.gemini();
    let (plugins, ..) = setup_for(&world, &["claude-code", "gemini-cli"]);
    let current = plugins.current().unwrap();
    // Check 17: fstack is a Claude Code plugin; northwind-review a Gemini extension only (P9).
    let fstack = plugin_named(&current, "fstack");
    assert_eq!(fstack.cant_use, [PluginAgent::GeminiCli]);
    let error = plugins
        .plan_install(&fstack.id, PluginAgent::GeminiCli)
        .unwrap_err();
    assert_eq!(error.message, "Gemini CLI can't use this plugin.");
    let review = plugin_named(&current, "northwind-review");
    assert_eq!(review.cant_use, [PluginAgent::ClaudeCode]);
    // A linked folder has no source to install from (A2).
    let scratch = plugin_named(&current, "scratch");
    assert_eq!(scratch.no_source, [PluginAgent::ClaudeCode]);
}

#[cfg(unix)]
#[test]
fn gemini_cli_installs_a_repositorys_root_extension_and_uninstalls_it_by_name() {
    let world = World::new();
    world.gemini();
    let style = world
        .home()
        .join(".pi/agent/git/github.com/northwind/style-extension");
    write(
        &style.join("gemini-extension.json"),
        json!({"name": "style-extension", "version": "2.0.0"}).to_string(),
    );
    world.pi_packages(&[json!("git:github.com/northwind/style-extension")]);
    let chosen = ["pi", "gemini-cli"];
    let (plugins, installers, bin) = setup_for(&world, &chosen);
    let current = plugins.current().unwrap();
    let style = plugin_named(&current, "style-extension").id.clone();
    let plan = plugins
        .plan_install(&style, PluginAgent::GeminiCli)
        .unwrap();
    assert_eq!(plan.source, "github.com/northwind/style-extension");
    assert_eq!(
        plan.commands,
        [
            "gemini extensions install https://github.com/northwind/style-extension \
          --consent --skip-settings"
        ]
    );
    // A Gemini extension whose root has a skills folder is a Pi package too.
    let review = plugin_named(&current, "northwind-review");
    assert!(review.cant_use.is_empty());
    let pi = plugins.plan_install(&review.id, PluginAgent::Pi).unwrap();
    assert_eq!(
        pi.commands,
        ["pi install git:github.com/northwind/review-extension"]
    );

    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "gemini",
        &format!("echo \"$*\" >> '{}'\nexit 0", calls.display()),
    );
    let before = tree(&world.home());
    let change = |plugin: &PluginId, action, confirmed| PluginChange {
        plugin: plugin.clone(),
        agent: PluginAgent::GeminiCli,
        action,
        confirmed,
    };
    let changes = [
        change(&style, PluginAction::Install, Some(plan)),
        change(&review.id, PluginAction::Uninstall, None),
    ];
    for change in changes {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    // Gemini CLI's update asks its own consent again whenever the extension's files change, and
    // takes no `--consent`, so it can't run from SkillBinder (A8).
    let update = change(&review.id, PluginAction::Update, None);
    assert!(plugins.change(&installers, &update, &world.log()).is_err());
    // Check 18: Gemini CLI's own commands; check 21: nothing else written.
    assert_eq!(
        fs::read_to_string(&calls).unwrap(),
        "extensions install https://github.com/northwind/style-extension --consent \
         --skip-settings\nextensions uninstall northwind-review\n"
    );
    assert_eq!(tree(&world.home()), before);
}

#[test]
fn a_gemini_extension_pi_installed_is_one_plugin_with_gemini_clis() {
    let world = World::new();
    world.gemini();
    let review = world
        .home()
        .join(".pi/agent/git/github.com/northwind/review-extension");
    copy(
        &world.home().join(".gemini/extensions/northwind-review"),
        &review,
    );
    world.pi_packages(&[json!("git:github.com/northwind/review-extension")]);
    let found = world.read(&["pi", "gemini-cli"]);
    // Pi names it from its gemini-extension.json, so it joins Gemini CLI's row (A5).
    let review = plugin(&found, "northwind-review");
    let agents: Vec<_> = review.installs.iter().map(|i| i.agent).collect();
    assert_eq!(agents, [PluginAgent::Pi, PluginAgent::GeminiCli]);
}

/// Copies the files of `from` to `to`.
fn copy(from: &Path, to: &Path) {
    for (path, bytes) in tree(from) {
        write(&to.join(path.strip_prefix(from).unwrap()), bytes);
    }
}
