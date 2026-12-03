//! Installing a plugin into another agent (P6, P11, A2): the plan its consent names, and the
//! commands it runs against fake `copilot` and `codex` programs that record their arguments.

use super::commands::setup_for;
#[cfg(unix)]
use super::commands::stub;
use super::*;

fn id(plugins: &Plugins, name: &str) -> PluginId {
    plugin_named(&plugins.current().unwrap(), name).id.clone()
}

/// Install of `name` into `agent`, confirming the plan as it stands.
fn install(plugins: &Plugins, name: &str, agent: PluginAgent) -> PluginChange {
    let plugin = id(plugins, name);
    PluginChange {
        confirmed: plugins.plan_install(&plugin, agent).ok(),
        plugin,
        agent,
        action: PluginAction::Install,
    }
}

/// A fake `program` that appends its arguments to `calls` and exits `0`.
#[cfg(unix)]
fn recorder(bin: &Path, program: &str, calls: &Path, then: &str) {
    stub(
        bin,
        program,
        &format!("echo \"$*\" >> '{}'\n{then}\nexit 0", calls.display()),
    );
}

#[cfg(unix)]
fn lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[cfg(unix)]
#[test]
fn install_into_copilot_knowing_the_marketplace_runs_its_one_command() {
    let world = World::new();
    world.copilot(true);
    let config = world.home().join(".copilot/config.json");
    let next = world.root.path().join("next.json");
    fs::copy(&config, &next).unwrap();
    world.copilot(false);
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "github-copilot"]);
    let fstack = id(&plugins, "fstack");
    let before = tree(&world.home());

    // Check 10: the dialog names fedemas, 10 skills, and the one command; planning runs nothing.
    let plan = plugins
        .plan_install(&fstack, PluginAgent::GitHubCopilot)
        .unwrap();
    assert_eq!(
        plan,
        PluginInstallPlan {
            source: "fedemas".into(),
            skills: 10,
            hooks: 0,
            mcp_servers: 0,
            marketplace: None,
            commands: vec!["copilot plugin install fstack@fedemas".into()],
        }
    );
    let calls = world.root.path().join("calls");
    let copy = format!("cp '{}' '{}'", next.display(), config.display());
    recorder(&bin, "copilot", &calls, &copy);
    assert_eq!(tree(&world.home()), before);

    let change = install(&plugins, "fstack", PluginAgent::GitHubCopilot);
    plugins.change(&installers, &change, &world.log()).unwrap();
    assert_eq!(lines(&calls), ["plugin install fstack@fedemas"]);
    // Check 21: only what the installer wrote changed.
    let mut expected = before;
    expected.insert(config.clone(), fs::read(&next).unwrap());
    assert_eq!(tree(&world.home()), expected);
    world.refresh(&plugins, &["claude-code", "github-copilot"]);
    let current = plugins.current().unwrap();
    let fstack = plugin_named(&current, "fstack");
    assert!(fstack.install(PluginAgent::GitHubCopilot).is_some());
}

#[cfg(unix)]
#[test]
fn install_into_codex_lacking_the_marketplace_adds_the_marketplaces_own_repository_first() {
    let world = World::new();
    world.codex();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "codex"]);
    let matt = id(&plugins, "mattpocock-skills");

    // Check 11: the added step names the marketplace's repository, never the plugin's own.
    let plan = plugins.plan_install(&matt, PluginAgent::Codex).unwrap();
    assert_eq!(
        plan.marketplace,
        Some(MarketplaceStep {
            name: "claude-plugins-official".into(),
            repository: "anthropics/claude-plugins-official".into(),
        })
    );
    let commands = [
        "codex plugin marketplace add anthropics/claude-plugins-official",
        "codex plugin add mattpocock-skills@claude-plugins-official",
    ];
    assert_eq!(plan.commands, commands);
    let calls = world.root.path().join("calls");
    recorder(&bin, "codex", &calls, "");
    let before = tree(&world.home());

    let change = install(&plugins, "mattpocock-skills", PluginAgent::Codex);
    plugins.change(&installers, &change, &world.log()).unwrap();
    let ran = lines(&calls);
    assert_eq!(
        ran,
        commands.map(|command| command.trim_start_matches("codex ").to_owned())
    );
    assert!(ran.iter().all(|call| !call.contains("mattpocock/skills")));
    assert_eq!(tree(&world.home()), before);
}

#[cfg(unix)]
#[test]
fn a_failing_install_reports_its_last_error_line_and_runs_no_further_command() {
    let world = World::new();
    world.codex();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "codex"]);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "codex",
        &format!(
            "echo \"$*\" >> '{}'\necho 'Cloning anthropics/claude-plugins-official' >&2\n\
             echo 'Error: repository not found' >&2\nexit 1",
            calls.display()
        ),
    );
    let change = install(&plugins, "mattpocock-skills", PluginAgent::Codex);
    let error = plugins
        .change(&installers, &change, &world.log())
        .unwrap_err();
    // Check 12: the last line shows; the full output goes to the log with the error.
    assert_eq!(error.message, "Error: repository not found");
    assert!(error.cause.unwrap().contains("Cloning"));
    assert_eq!(
        lines(&calls),
        ["plugin marketplace add anthropics/claude-plugins-official"]
    );
}

#[test]
fn a_missing_program_fails_the_install_as_connect_does() {
    let world = World::new();
    world.copilot(false);
    let (plugins, installers, _) = setup_for(&world, &["claude-code", "github-copilot"]);
    let change = install(&plugins, "fstack", PluginAgent::GitHubCopilot);
    let error = plugins
        .change(&installers, &change, &world.log())
        .unwrap_err();
    // Check 14.
    assert_eq!(error.message, "copilot not found.");
}

#[test]
fn a_local_plugin_or_an_unrecorded_marketplace_has_no_source_to_install_from() {
    let world = World::new();
    world.copilot(true);
    world.codex();
    // Claude Code's claude-plugins-official is a folder, so no agent records its repository.
    write(
        &world.home().join(".claude/plugins/known_marketplaces.json"),
        json!({
            "fedemas": {"source": {"source": "github", "repo": "mastro993/fstack"}},
            "claude-plugins-official": {"source": {"source": "directory", "path": "/tmp/m"}},
        })
        .to_string(),
    );
    let (plugins, ..) = setup_for(&world, &["claude-code", "github-copilot", "codex"]);
    let current = plugins.current().unwrap();
    // Check 13: a local plugin can't be installed elsewhere (A2).
    let notes = plugin_named(&current, "notes");
    assert_eq!(
        notes.no_source,
        [PluginAgent::GitHubCopilot, PluginAgent::Codex]
    );
    let error = plugins
        .plan_install(&notes.id, PluginAgent::Codex)
        .unwrap_err();
    assert_eq!(error.message, "No source to install from.");
    assert_eq!(
        plugin_named(&current, "frontend-design").no_source,
        [PluginAgent::GitHubCopilot, PluginAgent::Codex]
    );
    // fedemas's repository is recorded, so fstack installs anywhere it lacks.
    assert!(plugin_named(&current, "fstack").no_source.is_empty());
}

#[test]
fn the_plan_counts_the_hooks_and_mcp_servers_the_plugin_adds() {
    let world = World::new();
    world.codex();
    let review = world
        .home()
        .join(".claude/plugins/cache/claude-plugins-official/review-kit/2.0.0");
    write(
        &review.join("plugin.json"),
        json!({"skills": ["./extra/reviewing", "./more"], "mcpServers": "./servers.json",
            "hooks": {"PreToolUse": [{"matcher": "Edit", "hooks": [
                {"type": "command", "command": "a"}, {"type": "command", "command": "b"}]}]}})
        .to_string(),
    );
    write(
        &review.join("servers.json"),
        json!({"mcpServers": {"lint": {"command": "lint"}}}).to_string(),
    );
    let fstack_root = world
        .home()
        .join(".claude/plugins/cache/fedemas/fstack/0.9.0");
    write(
        &fstack_root.join("hooks/hooks.json"),
        json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "c"}]}]}}).to_string(),
    );
    write(
        &fstack_root.join(".mcp.json"),
        json!({"mcpServers": {"a": {}, "b": {}}}).to_string(),
    );
    let (plugins, ..) = setup_for(&world, &["claude-code", "codex"]);
    let plan = plugins
        .plan_install(&id(&plugins, "review-kit"), PluginAgent::Codex)
        .unwrap();
    assert_eq!((plan.skills, plan.hooks, plan.mcp_servers), (2, 2, 1));
    let plugins_ = Plugins::default();
    world.refresh(&plugins_, &["claude-code", "github-copilot"]);
    let plan = plugins_
        .plan_install(&id(&plugins_, "fstack"), PluginAgent::GitHubCopilot)
        .unwrap();
    assert_eq!((plan.hooks, plan.mcp_servers), (1, 2));
}

#[test]
fn an_agent_that_has_the_plugin_is_not_offered_its_install() {
    let world = World::new();
    let (plugins, ..) = setup_for(&world, &["claude-code"]);
    let error = plugins
        .plan_install(&id(&plugins, "fstack"), PluginAgent::ClaudeCode)
        .unwrap_err();
    assert_eq!(error.message, "Claude Code already has fstack.");
}

#[test]
fn each_row_serves_its_agent_and_offers_update_only_where_its_installer_has_one() {
    for (row, agent) in TABLE.iter().zip(PluginAgent::ALL) {
        assert_eq!(row.agent, agent);
        assert_eq!(super::super::row(agent).agent, agent);
        let update = (row.arguments)(PluginAction::Update, "fstack@fedemas");
        assert_eq!(update.is_some(), agent.updates(), "{}", agent.name());
    }
    assert_eq!(
        (TABLE[2].arguments)(PluginAction::Uninstall, "fstack@fedemas"),
        Some(vec![
            "plugin".into(),
            "remove".into(),
            "fstack@fedemas".into()
        ])
    );
}

#[test]
fn an_agent_whose_records_could_not_be_read_is_not_offered_install() {
    let world = World::new();
    world.copilot(false);
    write(&world.home().join(".copilot/config.json"), "{");
    let (plugins, ..) = setup_for(&world, &["claude-code", "github-copilot"]);
    let fstack = id(&plugins, "fstack");
    let error = plugins
        .plan_install(&fstack, PluginAgent::GitHubCopilot)
        .unwrap_err();
    assert_eq!(error.message, "Couldn't read GitHub Copilot's plugins.");
}

#[test]
fn install_takes_any_installs_marketplace_when_the_first_install_has_none() {
    let world = World::new();
    world.copilot(true);
    world.codex();
    // Claude Code lacks mattpocock-skills, which Copilot has straight from its repository and
    // Codex from claude-plugins-official.
    let records = world.installed_plugins();
    let mut claude: serde_json::Value =
        serde_json::from_slice(&fs::read(&records).unwrap()).unwrap();
    claude["plugins"]
        .as_object_mut()
        .unwrap()
        .remove("mattpocock-skills@claude-plugins-official");
    write(&records, claude.to_string());
    let codex = world.home().join(".codex");
    write(
        &codex.join(".tmp/marketplaces/claude-plugins-official/.claude-plugin/marketplace.json"),
        json!({"plugins": [{"name": "mattpocock-skills",
            "source": {"source": "url", "url": "https://github.com/mattpocock/skills.git"}}]})
        .to_string(),
    );
    let config = fs::read_to_string(world.codex_config()).unwrap();
    write(
        &world.codex_config(),
        config
            + "\n[marketplaces.claude-plugins-official]\nsource_type = \"git\"\n\
               source = \"https://github.com/anthropics/claude-plugins-official.git\"\n\n\
               [plugins.\"mattpocock-skills@claude-plugins-official\"]\nenabled = true\n",
    );
    let (plugins, ..) = setup_for(&world, &ALL);
    let current = plugins.current().unwrap();
    let matt = plugin_named(&current, "mattpocock-skills");
    let agents: Vec<PluginAgent> = matt.installs.iter().map(|install| install.agent).collect();
    assert_eq!(agents, [PluginAgent::GitHubCopilot, PluginAgent::Codex]);
    // Only Kiro CLI, which installs from its own catalog alone, has no source (A2).
    assert_eq!(matt.no_source, [PluginAgent::KiroCli]);
    let plan = plugins
        .plan_install(&matt.id, PluginAgent::ClaudeCode)
        .unwrap();
    assert_eq!(plan.source, "claude-plugins-official");
    assert_eq!(plan.marketplace, None);
    assert_eq!(
        plan.commands,
        ["claude plugin install mattpocock-skills@claude-plugins-official --scope user"]
    );
}

#[cfg(unix)]
#[test]
fn copilot_and_codex_update_and_uninstall_run_their_own_commands_and_write_nothing() {
    let world = World::new();
    world.copilot(true);
    world.codex();
    let (plugins, installers, bin) = setup_for(&world, &ALL);
    let calls = world.root.path().join("calls");
    recorder(&bin, "copilot", &calls, "");
    recorder(&bin, "codex", &calls, "");
    let before = tree(&world.home());
    let change = |name: &str, agent, action| PluginChange {
        plugin: id(&plugins, name),
        agent,
        action,
        confirmed: None,
    };
    for change in [
        // Check 9: Copilot's behind install updates by its key, without a dialog.
        change("fstack", PluginAgent::GitHubCopilot, PluginAction::Update),
        change(
            "mattpocock-skills",
            PluginAgent::GitHubCopilot,
            PluginAction::Uninstall,
        ),
        change("fstack", PluginAgent::Codex, PluginAction::Uninstall),
    ] {
        plugins.change(&installers, &change, &world.log()).unwrap();
    }
    assert_eq!(
        lines(&calls),
        [
            "plugin update fstack@fedemas",
            "plugin uninstall mattpocock-skills",
            "plugin remove fstack@fedemas",
        ]
    );
    // Check 21: the fakes wrote nothing, so nothing changed.
    assert_eq!(tree(&world.home()), before);
    let update = change("fstack", PluginAgent::Codex, PluginAction::Update);
    assert!(plugins.change(&installers, &update, &world.log()).is_err());
}

#[cfg(unix)]
#[test]
fn install_runs_only_the_plan_the_user_confirmed() {
    let world = World::new();
    world.codex();
    let (plugins, installers, bin) = setup_for(&world, &["claude-code", "codex"]);
    let calls = world.root.path().join("calls");
    recorder(&bin, "codex", &calls, "");
    // Confirmed while Codex lacked claude-plugins-official, so with the marketplace step.
    let confirmed = install(&plugins, "mattpocock-skills", PluginAgent::Codex);
    assert!(confirmed.confirmed.as_ref().unwrap().marketplace.is_some());
    // Codex added the marketplace meanwhile; a read sees it before the user clicks Install.
    let config = fs::read_to_string(world.codex_config()).unwrap();
    write(
        &world.codex_config(),
        config
            + "\n[marketplaces.claude-plugins-official]\nsource_type = \"git\"\n\
               source = \"https://github.com/anthropics/claude-plugins-official.git\"\n",
    );
    world.refresh(&plugins, &["claude-code", "codex"]);
    let error = plugins
        .change(&installers, &confirmed, &world.log())
        .unwrap_err();
    assert_eq!(error.category, ErrorCategory::Stale);
    let unconfirmed = PluginChange {
        confirmed: None,
        ..confirmed
    };
    assert!(
        plugins
            .change(&installers, &unconfirmed, &world.log())
            .is_err()
    );
    assert!(lines(&calls).is_empty(), "nothing ran");
}
