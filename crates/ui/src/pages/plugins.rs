//! Agents' plugins in Library (ADR 0034, 0041): the Plugins tab, a plugin's page, and a plugin
//! skill's page, read-only but for the plugin page's Install, Update, and Uninstall, which run the
//! agent's own installer. Plugins come from the snapshot; a page reads its README or SKILL.md from
//! the engine when it opens.

mod agents;
mod page;
mod rows;
mod skill_page;
pub(crate) mod tab;
#[cfg(test)]
mod tests;

pub(crate) use agents::change;
pub(crate) use page::view;
pub(crate) use rows::Rows;
pub(crate) use skill_page::view as skill_view;
pub(crate) use tab::read_error;

use crate::logos::agent_logo;
use crate::pages::library::LibraryTab;
use crate::state::{Route, State, WindowState};
use rune::machine::Attempt;
use rune::{El, TextEdit, icon, row};
use rune_kit::Kit;
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::breadcrumb::crumb;
use skillbinder_design::icons::PUZZLE;
use skillbinder_design::library::AVATAR_LIMIT;
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::radius;
use skillbinder_proto::{
    AppResult, AppSnapshot, Plugin, PluginAgent, PluginFile, PluginId, PluginInstall,
};

/// The plugin pages' part of the window. The commands that run outlast the page; the rest is the
/// open page's.
#[derive(Default)]
pub(crate) struct PluginsPage {
    pub(crate) rows: Rows,
    /// The Plugins tab's search, by plugin name.
    search: TextEdit,
    /// The newest read of the open page's README or SKILL.md. An older read's result is dropped.
    read: Option<Attempt>,
    /// The file as last read, with the route it is for.
    file: Option<(Route, PluginFile)>,
}

impl PluginsPage {
    /// The window left the page: its file, search, errors, and kept plugin go.
    pub(crate) fn leave(&mut self) {
        self.rows.leave();
        self.search = TextEdit::default();
        self.read = None;
        self.file = None;
    }
}

fn part(s: &mut State) -> Option<&mut PluginsPage> {
    s.window.as_mut().map(|window| &mut window.pages.plugins)
}

/// The plugin `id`, while the last read lists it or its open page keeps it.
pub(crate) fn plugin<'a>(s: &'a State, id: &PluginId) -> Option<&'a Plugin> {
    let kept = || s.window.as_ref()?.pages.plugins.rows.kept(id);
    s.snapshot.plugins.plugin(id).or_else(kept)
}

/// Follows `snapshot` from `previous` before the page falls back: a page follows its plugin to a
/// new id, and one uninstalled from its last agent stays. Returns whether the page holds.
pub(crate) fn follow(
    window: &mut WindowState,
    previous: &AppSnapshot,
    snapshot: &AppSnapshot,
) -> bool {
    let rows = &window.pages.plugins.rows;
    let old = match window.nav.route() {
        Route::Plugin(id) | Route::PluginSkill(id, _) => previous
            .plugins
            .plugin(id)
            .or_else(|| rows.kept(id))
            .cloned(),
        _ => None,
    };
    if let Some(route) = rows::renamed(window.nav.route(), old.as_ref(), snapshot) {
        window.nav.redirect(route);
    }
    window.pages.plugins.rows.hold(window.nav.route(), snapshot)
}

/// Shows Library's Plugins tab when a plugin's page, `from`, fell back to Library.
pub(crate) fn fell_back(window: &mut WindowState, from: &Route) {
    let plugin_page = matches!(from, Route::Plugin(_) | Route::PluginSkill(..));
    if plugin_page && window.nav.route() == &Route::Library {
        window.pages.library.tab = LibraryTab::Plugins;
    }
}

/// The window arrived at a page: a plugin's page keeps its plugin, and it or a plugin skill's
/// page reads its file.
pub(crate) fn opened(s: &mut State) {
    if let Some(window) = &mut s.window {
        let route = window.nav.route().clone();
        window.pages.plugins.rows.open(&route, &s.snapshot);
    }
    read(s);
}

/// Whether the open plugin page's files now come from another install: the engine reads them
/// from the newest install's folder, so a page whose plugin's newest version moved, as when the
/// newest copy is uninstalled and an older one remains, reads its file again.
pub(crate) fn moved(window: &WindowState, previous: &AppSnapshot, snapshot: &AppSnapshot) -> bool {
    let (Route::Plugin(id) | Route::PluginSkill(id, _)) = window.nav.route() else {
        return false;
    };
    let newest = |snapshot: &AppSnapshot| {
        snapshot
            .plugins
            .plugin(id)
            .map(|p| p.version().map(str::to_owned))
    };
    match (newest(previous), newest(snapshot)) {
        (Some(before), Some(after)) => before != after,
        _ => false,
    }
}

/// Reads the open plugin page's README, or plugin skill page's SKILL.md; the file shown stays
/// until the read lands.
pub(crate) fn read(s: &mut State) {
    let Some(window) = &mut s.window else {
        return;
    };
    let route = window.nav.route().clone();
    let (id, slug) = match route.clone() {
        Route::Plugin(id) => (id, None),
        Route::PluginSkill(id, slug) => (id, Some(slug)),
        _ => return,
    };
    let attempt = s.attempts.next();
    window.pages.plugins.read = Some(attempt);
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let file = match slug {
            None => client.preview_plugin(id).await,
            Some(slug) => client.preview_plugin_skill(id, slug).await,
        };
        app.update(move |s, _| landed(s, attempt, route, file));
    });
}

/// Shows a read's file; a refused read shows in the error notice.
fn landed(s: &mut State, attempt: Attempt, route: Route, file: AppResult<PluginFile>) {
    let Some(window) = &mut s.window else {
        return;
    };
    let page = &mut window.pages.plugins;
    if page.read != Some(attempt) {
        return;
    }
    match file {
        Ok(file) => page.file = Some((route, file)),
        Err(error) => window.error = Some(error),
    }
}

/// The open page's file, once read, when it is `route`'s.
fn file<'a>(s: &'a State, route: &Route) -> Option<&'a PluginFile> {
    let (shown, file) = s.window.as_ref()?.pages.plugins.file.as_ref()?;
    (shown == route).then_some(file)
}

/// The plugin agents among your agents, by name: the Agents card's rows.
fn chosen_agents(snapshot: &AppSnapshot) -> Vec<PluginAgent> {
    let chosen = |agent: &PluginAgent| {
        let mut agents = snapshot.agents.iter();
        agents.any(|option| option.chosen && option.id == agent.id())
    };
    let mut agents: Vec<PluginAgent> = PluginAgent::ALL.into_iter().filter(chosen).collect();
    agents.sort_by_key(|agent| agent.name());
    agents
}

/// `agent`'s row's status on `plugin`'s page: its install's, or, when it lacks the plugin and
/// can't use it, "Not installed · Gemini CLI can't use this plugin" (P9).
fn agent_status(plugin: &Plugin, agent: PluginAgent) -> String {
    match plugin.install(agent) {
        None if plugin.cant_use.contains(&agent) => {
            format!("Not installed · {} can't use this plugin", agent.name())
        }
        install => install_status(install),
    }
}

/// An agent row's status: "Installed · 0.9.0", with "· Off" when the agent turned it off (P7),
/// or "Not installed".
fn install_status(install: Option<&PluginInstall>) -> String {
    let Some(install) = install else {
        return "Not installed".to_owned();
    };
    let version = install
        .version
        .iter()
        .map(|version| format!(" · {version}"));
    let off = install.off.then_some(" · Off".to_owned());
    std::iter::once("Installed".to_owned())
        .chain(version)
        .chain(off)
        .collect()
}

/// What an agent row's name says in its tooltip when the agent has another word for a plugin
/// (P5): "Qwen Code calls plugins extensions".
fn word_tip(agent: PluginAgent) -> Option<String> {
    let word = agent.word();
    (word != "plugin").then(|| format!("{} calls plugins {word}s", agent.name()))
}

/// "10 skills", or "1 skill".
pub(crate) fn skills_label(count: usize) -> String {
    let unit = if count == 1 { "skill" } else { "skills" };
    format!("{count} {unit}")
}

/// The logos of the agents that have `plugin`, ringed in `ring`.
pub(crate) fn install_logos(plugin: &Plugin, ring: rune::Color, k: &Kit) -> El {
    let installs = plugin.installs.iter();
    let logos: Vec<Logo> = installs
        .map(|install| agent_logo(install.agent.id()))
        .collect();
    avatar_stack(&logos, AVATAR_LIMIT, ring, ring, k)
}

/// The puzzle glyph `size` on a muted tile `tile` square: a plugin's mark.
fn plugin_tile(size: f32, tile: f32, k: &Kit) -> El {
    row()
        .size(tile, tile)
        .center()
        .radius(radius::MD)
        .fill(k.c.hover)
        .a11y_hidden()
        .child(icon(&PUZZLE, size).color(k.c.text_muted))
}

/// Library › Plugins, the crumbs over a plugin's pages, which open All skills and the Plugins tab.
fn crumbs(k: &Kit) -> [El; 2] {
    let to = |tab: LibraryTab| {
        move |s: &mut State| {
            s.navigate(|nav| nav.go(Route::Library));
            if let Some(window) = &mut s.window
                && window.nav.route() == &Route::Library
            {
                window.pages.library.tab = tab.clone();
            }
        }
    };
    [
        crumb("crumb-library", "Library", to(LibraryTab::All), k),
        crumb("crumb-plugins", "Plugins", to(LibraryTab::Plugins), k),
    ]
}

/// Opens `route`, one of a plugin's pages.
fn open(route: Route) -> impl Fn(&mut State) + 'static {
    move |s: &mut State| s.navigate(|nav| nav.go(route.clone()))
}
