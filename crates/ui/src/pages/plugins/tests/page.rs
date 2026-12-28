//! A plugin's page: its header, each agent's state and what it can do, and Install's, Update's,
//! and Uninstall's flow.

use super::{FSTACK, click, fstack, route, snapshot};
use crate::dialogs::{DialogState, install_plugin};
use crate::state::Route;
use crate::testing::World;
use skillbinder_proto::{MarketplaceStep, PluginAction, PluginAgent, PluginId, PluginInstallPlan};

fn on_page(id: &str) -> World {
    let mut world = super::on_tab(snapshot());
    click(&mut world, &format!("plugin-{id}"));
    world
}

fn status(world: &World, agent: &str) -> Option<String> {
    world.text_of(&format!("plugin-agent-{agent}-detail"))
}

fn running(world: &World, agent: PluginAgent) -> Option<PluginAction> {
    let window = world.rt.state.window.as_ref()?;
    window
        .pages
        .plugins
        .rows
        .running(&PluginId(FSTACK.to_owned()), agent)
}

/// Opens the install confirmation for `pending`, as a plan that landed does.
fn ask(world: &mut World, pending: install_plugin::Pending) {
    let app = world.rt.state.svc.app.clone();
    app.update(move |s, _| install_plugin::ask(s, pending));
    world.frame();
    world.frame();
}

fn dialog_open(world: &World) -> bool {
    let window = world.rt.state.window.as_ref();
    window.is_some_and(|window| !matches!(window.dialog, DialogState::None))
}

#[test]
fn the_header_names_the_plugin_its_source_repository_and_highest_version() {
    let world = on_page(FSTACK);
    assert_eq!(world.text_of("plugin-name").as_deref(), Some("fstack"));
    let description = world.text_of("plugin-description");
    assert_eq!(
        description.as_deref(),
        Some("Feature work, start to finish.")
    );
    assert_eq!(
        world.name_of("plugin-repository").as_deref(),
        Some("mastro993/fstack")
    );
    assert_eq!(world.text_of("plugin-version").as_deref(), Some("0.9.0"));
    assert!(world.shows_text("fedemas"));
    assert_eq!(world.text_of("plugin-skills-count").as_deref(), Some("2"));
    let skills: Vec<String> = world.keys("plugin-skill-").into_iter().collect();
    assert!(skills.starts_with(&["plugin-skill-feature-design".to_owned()]));
}

#[test]
fn each_agent_shows_its_state_and_what_it_can_do() {
    let world = on_page(FSTACK);
    let agents = world.keys("plugin-agent-").into_iter();
    let rows: Vec<String> = agents.filter(|key| key.ends_with("-title")).collect();
    let names: Vec<String> = rows.iter().filter_map(|key| world.text_of(key)).collect();
    assert_eq!(
        names,
        ["Claude Code", "Codex", "Gemini CLI", "GitHub Copilot"]
    );
    assert_eq!(
        status(&world, "claude-code").as_deref(),
        Some("Installed · 0.9.0")
    );
    assert!(world.shows("plugin-agent-claude-code-uninstall"));
    assert!(
        !world.shows("plugin-agent-claude-code-update"),
        "not behind"
    );
    assert_eq!(
        status(&world, "github-copilot").as_deref(),
        Some("Installed · 0.8.0")
    );
    assert!(
        world.shows("plugin-agent-github-copilot-update"),
        "behind Claude Code"
    );
    assert_eq!(status(&world, "codex").as_deref(), Some("Not installed"));
    assert!(world.shows("plugin-agent-codex-install"));
    let cant = "Not installed · Gemini CLI can't use this plugin";
    assert_eq!(status(&world, "gemini-cli").as_deref(), Some(cant));
    assert!(
        world
            .keys("plugin-agent-gemini-cli-")
            .iter()
            .all(|key| !key.ends_with("install"))
    );
}

#[test]
fn an_agent_with_the_plugin_off_says_so_and_one_without_a_source_cant_install() {
    let world = on_page("caveman");
    let off = status(&world, "claude-code");
    assert_eq!(off.as_deref(), Some("Installed · 1.1.1 · Off"));
    assert!(
        world.shows("plugin-agent-claude-code-uninstall"),
        "Off or not"
    );
    assert!(world.disabled("plugin-agent-codex-install"));
    let why = world.help_of("plugin-agent-codex-install");
    assert_eq!(why.as_deref(), Some("No source to install from"));
}

#[test]
fn an_agent_with_its_own_word_for_a_plugin_names_it_in_a_tooltip() {
    let world = on_page(FSTACK);
    let tip = world.help_of("plugin-agent-gemini-cli-title");
    assert_eq!(tip.as_deref(), Some("Gemini CLI calls plugins extensions"));
    assert_eq!(world.help_of("plugin-agent-claude-code-title"), None);
}

#[test]
fn install_names_the_source_what_it_adds_and_each_command_then_the_row_spins() {
    let mut world = on_page(FSTACK);
    let plan = PluginInstallPlan {
        source: "fedemas".to_owned(),
        skills: 2,
        hooks: 1,
        mcp_servers: 0,
        marketplace: Some(MarketplaceStep {
            name: "fedemas".to_owned(),
            repository: "mastro993/fstack".to_owned(),
        }),
        commands: vec![
            "codex plugin marketplace add mastro993/fstack".to_owned(),
            "codex plugin add fstack@fedemas".to_owned(),
        ],
    };
    let id = PluginId(FSTACK.to_owned());
    let name = "fstack".to_owned();
    let pending = install_plugin::Pending::new(id, name, PluginAgent::Codex, plan);
    ask(&mut world, pending);
    assert!(world.shows_text("Install fstack in Codex?"));
    let summary = world.text_of("install-plugin-line-0");
    assert_eq!(summary.as_deref(), Some("From fedemas · 2 skills · 1 hook"));
    let step = world.text_of("install-plugin-line-1");
    assert_eq!(
        step.as_deref(),
        Some("Adds marketplace fedemas (mastro993/fstack)")
    );
    let first = world.text_of("install-plugin-command-0-command");
    assert_eq!(
        first.as_deref(),
        Some("codex plugin marketplace add mastro993/fstack")
    );
    assert!(world.shows("install-plugin-command-1"));
    click(&mut world, "install-plugin-confirm");
    assert!(!dialog_open(&world));
    assert_eq!(
        running(&world, PluginAgent::Codex),
        Some(PluginAction::Install)
    );
    let row = world.keys("plugin-agent-codex-install");
    assert_eq!(
        row,
        ["plugin-agent-codex-install"],
        "the row's button stays, spinning"
    );
}

/// Installing fstack into Codex, as its plan landed.
fn codex_install() -> install_plugin::Pending {
    let plan = PluginInstallPlan {
        source: "fedemas".to_owned(),
        skills: 2,
        hooks: 0,
        mcp_servers: 0,
        marketplace: None,
        commands: vec!["codex plugin add fstack@fedemas".to_owned()],
    };
    install_plugin::Pending::new(fstack().id, "fstack".to_owned(), PluginAgent::Codex, plan)
}

#[test]
fn cancel_runs_nothing() {
    let mut world = on_page(FSTACK);
    ask(&mut world, codex_install());
    click(&mut world, "install-plugin-cancel");
    assert!(!dialog_open(&world));
    assert_eq!(running(&world, PluginAgent::Codex), None);
}

#[test]
fn a_plan_that_lands_late_asks_nothing_off_the_page_or_over_another_dialog() {
    let mut world = on_page(FSTACK);
    click(&mut world, "nav-library");
    ask(&mut world, codex_install());
    assert!(!dialog_open(&world), "the user left the plugin's page");
    let mut world = on_page(FSTACK);
    click(&mut world, "plugin-agent-claude-code-uninstall");
    ask(&mut world, codex_install());
    assert!(world.shows_text("Uninstall fstack from Claude Code?"));
    assert!(!world.shows_text("Install fstack in Codex?"));
}

#[test]
fn an_install_whose_plan_fails_shows_the_reason_under_its_row() {
    let mut world = on_page(FSTACK);
    // The world's engine reads no plugin, so it can't plan one the fixture lists.
    click(&mut world, "plugin-agent-codex-install");
    world.until("the plan fails", |rt| {
        let elements = rt.elements();
        elements
            .iter()
            .any(|e| e.key.as_deref() == Some("plugin-agent-codex-error"))
    });
    assert!(!dialog_open(&world), "nothing to confirm");
    assert_eq!(route(&world), Some(Route::Plugin(fstack().id)));
}

#[test]
fn uninstall_asks_first_and_a_failure_shows_the_agents_last_error() {
    let mut world = on_page(FSTACK);
    click(&mut world, "plugin-agent-claude-code-uninstall");
    assert!(world.shows_text("Uninstall fstack from Claude Code?"));
    assert_eq!(
        running(&world, PluginAgent::ClaudeCode),
        None,
        "nothing runs yet"
    );
    click(&mut world, "uninstall-plugin-confirm");
    assert!(!dialog_open(&world));
    assert_eq!(
        running(&world, PluginAgent::ClaudeCode),
        Some(PluginAction::Uninstall)
    );
    assert!(
        world.disabled("plugin-agent-claude-code-uninstall"),
        "it waits"
    );
    assert!(
        !world.disabled("plugin-agent-github-copilot-uninstall"),
        "others stay usable"
    );
    // The world's engine has no such plugin to uninstall, so the command fails.
    world.until("the uninstall fails", |rt| {
        let elements = rt.elements();
        elements
            .iter()
            .any(|e| e.key.as_deref() == Some("plugin-agent-claude-code-error"))
    });
    assert_eq!(running(&world, PluginAgent::ClaudeCode), None);
    let error = world.text_of("plugin-agent-claude-code-error");
    assert!(error.is_some_and(|line| !line.is_empty()));
}

#[test]
fn update_runs_without_asking() {
    let mut world = on_page(FSTACK);
    click(&mut world, "plugin-agent-github-copilot-update");
    assert!(!dialog_open(&world));
    assert_eq!(
        running(&world, PluginAgent::GitHubCopilot),
        Some(PluginAction::Update)
    );
}
