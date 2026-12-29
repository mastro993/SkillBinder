//! The plugin pages on a world of plugins ([`snapshot`]): Library's Plugins tab here, a plugin's
//! page, a plugin skill's page, and Library's plugin rows in the folder.

mod library;
mod page;
mod skill_page;

use crate::pages::library::LibraryTab;
use crate::snapshot_query::fixture::places;
use crate::state::Route;
use crate::testing::World;
use skillbinder_proto::{
    AppError, AppSnapshot, Plugin, PluginAgent, PluginId, PluginInstall, PluginSkill, PluginSource,
};

const FSTACK: &str = "fstack@fedemas";

/// The places world with GitHub Copilot and Gemini CLI among your agents, a library skill
/// `caveman`, and two plugins: `fstack` from `fedemas`, in Claude Code at 0.9.0 and GitHub
/// Copilot at 0.8.0, which Gemini CLI can't use; and the local `caveman`, Off in Claude Code,
/// which no other agent has a source for.
fn snapshot() -> AppSnapshot {
    let mut snapshot = places()
        .agent(
            "github-copilot",
            "GitHub Copilot",
            ".github/skills",
            ".copilot/skills",
            true,
        )
        .agent(
            "gemini-cli",
            "Gemini CLI",
            ".gemini/skills",
            ".gemini/skills",
            true,
        )
        .skill("caveman", "Talks like a caveman.", None)
        .build();
    snapshot.plugins.reading = false;
    snapshot.plugins.plugins = vec![caveman(), fstack()];
    snapshot
}

fn install(agent: PluginAgent, version: &str, off: bool) -> PluginInstall {
    PluginInstall {
        agent,
        version: Some(version.to_owned()),
        off,
    }
}

fn skill(slug: &str) -> PluginSkill {
    PluginSkill {
        slug: slug.to_owned(),
        key: slug.to_owned(),
        description: format!("The {slug} skill."),
    }
}

fn fstack() -> Plugin {
    Plugin {
        id: PluginId(FSTACK.to_owned()),
        name: "fstack".to_owned(),
        description: "Feature work, start to finish.".to_owned(),
        source: PluginSource::Marketplace {
            name: "fedemas".to_owned(),
            repository: Some("mastro993/fstack".to_owned()),
            plugin: None,
        },
        skills: vec![skill("feature-design"), skill("tdd")],
        installs: vec![
            install(PluginAgent::ClaudeCode, "0.9.0", false),
            install(PluginAgent::GitHubCopilot, "0.8.0", false),
        ],
        no_source: Vec::new(),
        cant_use: vec![PluginAgent::GeminiCli],
        pinned: Vec::new(),
    }
}

fn caveman() -> Plugin {
    Plugin {
        id: PluginId("caveman".to_owned()),
        name: "caveman".to_owned(),
        description: String::new(),
        source: PluginSource::Local,
        skills: vec![skill("caveman")],
        installs: vec![install(PluginAgent::ClaudeCode, "1.1.1", true)],
        no_source: vec![PluginAgent::Codex, PluginAgent::GitHubCopilot],
        cant_use: Vec::new(),
        pinned: Vec::new(),
    }
}

fn click(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

fn route(world: &World) -> Option<Route> {
    let window = world.rt.state.window.as_ref();
    window.map(|window| window.nav.route().clone())
}

fn tab(world: &World) -> Option<LibraryTab> {
    let window = world.rt.state.window.as_ref();
    window.map(|window| window.pages.library.tab.clone())
}

/// The app on Library's Plugins tab over `snapshot`.
fn on_tab(snapshot: AppSnapshot) -> World {
    let mut world = World::showing(snapshot);
    click(&mut world, "library-plugins");
    world
}

/// The plugins the tab lists, in order.
fn listed(world: &World) -> Vec<String> {
    let rows = world.keys("plugin-").into_iter();
    let rows = rows.filter(|key| key.ends_with("-name"));
    rows.filter_map(|key| world.text_of(&key)).collect()
}

#[test]
fn the_plugins_tab_lists_each_plugin_once_sorted_with_its_source_skills_and_agents() {
    let world = on_tab(snapshot());
    assert_eq!(tab(&world), Some(LibraryTab::Plugins));
    assert_eq!(world.text_of("library-plugins-count").as_deref(), Some("2"));
    assert_eq!(listed(&world), ["caveman", "fstack"]);
    assert!(world.shows_text("fedemas") && world.shows_text("Local"));
    let skills = world.text_of(&format!("plugin-{FSTACK}-skills"));
    assert_eq!(skills.as_deref(), Some("2 skills"));
    assert_eq!(
        world.text_of("plugin-caveman-skills").as_deref(),
        Some("1 skill")
    );
    let agents = world.help_of(&format!("plugin-{FSTACK}-agents"));
    let both = "Installed in Claude Code as a plugin\nInstalled in GitHub Copilot as a plugin";
    assert_eq!(agents.as_deref(), Some(both));
}

#[test]
fn a_plugin_row_opens_its_page() {
    let mut world = on_tab(snapshot());
    click(&mut world, &format!("plugin-{FSTACK}"));
    assert_eq!(
        route(&world),
        Some(Route::Plugin(PluginId(FSTACK.to_owned())))
    );
}

#[test]
fn the_search_narrows_the_plugins_by_name() {
    let mut world = on_tab(snapshot());
    world.rt.click_by_role("textbox", "Search plugins");
    world.rt.paste("FST");
    world.frame();
    assert_eq!(listed(&world), ["fstack"]);
    world.rt.paste("zz");
    world.frame();
    assert!(listed(&world).is_empty());
    let none = world.text_of("plugins-no-match-title");
    assert_eq!(none.as_deref(), Some("No plugins match"));
}

#[test]
fn with_no_plugin_the_tab_says_so_and_an_unread_agent_says_why_instead() {
    let mut snapshot = snapshot();
    snapshot.plugins.plugins.clear();
    let mut world = on_tab(snapshot.clone());
    let none = world.text_of("plugins-empty-title");
    assert_eq!(none.as_deref(), Some("No plugins"));
    assert_eq!(world.text_of("library-plugins-count").as_deref(), Some("0"));
    let reason = AppError::validation("installed_plugins.json is malformed.");
    snapshot
        .plugins
        .errors
        .push((PluginAgent::ClaudeCode, reason));
    world.publish(snapshot);
    assert!(
        !world.shows("plugins-empty-title"),
        "never No plugins for it"
    );
    let line = world.text_of("plugins-error-claude-code-text");
    assert_eq!(line.as_deref(), Some("Couldn't read Claude Code's plugins"));
    let why = world.help_of("plugins-error-claude-code");
    assert_eq!(why.as_deref(), Some("installed_plugins.json is malformed."));
}

#[test]
fn placeholder_rows_stand_in_while_the_first_read_runs() {
    let mut snapshot = snapshot();
    snapshot.plugins.reading = true;
    snapshot.plugins.plugins.clear();
    let world = on_tab(snapshot);
    assert_eq!(world.keys("plugins-placeholder-").len(), 3);
    assert!(!world.shows("plugins-empty-title"));
}
