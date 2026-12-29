use crate::pages::agents::skills::{split_universal, your_agents};
use crate::snapshot_query::library_skill;
use skillbinder_proto::{AgentOption, AppSnapshot, PluginId, SkillId, WorkspaceId};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Route {
    Explore,
    #[default]
    Library,
    Skill(SkillId),
    /// A plugin's page, under Library's Plugins tab (ADR 0041).
    Plugin(PluginId),
    /// A plugin skill's page: its plugin and its slug.
    PluginSkill(PluginId, String),
    Workspace(WorkspaceId),
    /// One of your agents' page, by registry id.
    Agent(String),
    Universal,
    Sync,
    Settings,
}

/// Where a page whose subject `snapshot` no longer has leads, or `route` itself. A skill's page
/// stays while no library is loaded. A plugin no read lists opens Library, on its Plugins tab, and
/// a skill its plugin no longer ships opens the plugin; while plugins are read, nothing is gone,
/// so a page never bounces during a read.
fn fallback(snapshot: &AppSnapshot, route: Route) -> Route {
    let plugins = &snapshot.plugins;
    let plugin_gone = |id: &PluginId| !plugins.reading && plugins.plugin(id).is_none();
    let unshipped = |id: &PluginId, slug: &str| {
        let plugin = plugins.plugin(id);
        plugin.is_some_and(|plugin| !plugin.skills.iter().any(|skill| skill.slug == slug))
    };
    match route {
        Route::Skill(id)
            if snapshot.library.is_some() && library_skill(snapshot, &id).is_none() =>
        {
            Route::Library
        }
        Route::Workspace(id) if !snapshot.workspaces.iter().any(|w| w.id == id) => Route::Library,
        Route::Plugin(id) | Route::PluginSkill(id, _) if plugin_gone(&id) => Route::Library,
        Route::PluginSkill(id, slug) if unshipped(&id, &slug) => Route::Plugin(id),
        route => agent_fallback(&snapshot.agents, &snapshot.home, route),
    }
}

fn agent_fallback(agents: &[AgentOption], home: &str, route: Route) -> Route {
    let (universal, others) = split_universal(your_agents(agents), home);
    match route {
        Route::Agent(id) if universal.iter().any(|agent| agent.id == id) => Route::Universal,
        Route::Agent(id) if !others.iter().any(|agent| agent.id == id) => Route::Library,
        Route::Universal if universal.is_empty() => Route::Library,
        route => route,
    }
}

#[derive(Default)]
pub(crate) struct Nav {
    route: Route,
    history: History,
}

impl Nav {
    pub(crate) fn route(&self) -> &Route {
        &self.route
    }

    /// Goes to `route`, returning whether the page changed.
    pub(crate) fn go(&mut self, route: Route) -> bool {
        if self.route == route {
            return false;
        }
        let from = std::mem::replace(&mut self.route, route);
        self.history.push(from);
        true
    }

    /// Whether there is a page to go back to.
    pub(crate) fn can_go_back(&self) -> bool {
        !self.history.back.is_empty()
    }

    /// Whether there is a page to go forward to.
    pub(crate) fn can_go_forward(&self) -> bool {
        !self.history.forward.is_empty()
    }

    /// Goes back a page, returning whether there was one.
    pub(crate) fn back(&mut self) -> bool {
        let back = self.history.back(self.route.clone());
        self.step(back)
    }

    /// Goes forward a page, returning whether there was one.
    pub(crate) fn forward(&mut self) -> bool {
        let forward = self.history.forward(self.route.clone());
        self.step(forward)
    }

    /// Leaves a page whose subject `snapshot` no longer has, as [`fallback`] says, returning
    /// whether the page changed.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) -> bool {
        let route = fallback(snapshot, self.route.clone());
        self.redirect(route)
    }

    /// Shows `route` in place of the current page, outside the history, as when a plugin's page
    /// follows its plugin to a new id; returns whether the page changed.
    pub(crate) fn redirect(&mut self, route: Route) -> bool {
        std::mem::replace(&mut self.route, route) != self.route
    }

    fn step(&mut self, route: Option<Route>) -> bool {
        route.map(|route| self.route = route).is_some()
    }
}

#[derive(Default)]
struct History {
    back: Vec<Route>,
    forward: Vec<Route>,
}

impl History {
    fn push(&mut self, from: Route) {
        self.back.push(from);
        self.forward.clear();
    }

    fn back(&mut self, current: Route) -> Option<Route> {
        let route = self.back.pop()?;
        self.forward.push(current);
        Some(route)
    }

    fn forward(&mut self, current: Route) -> Option<Route> {
        let route = self.forward.pop()?;
        self.back.push(current);
        Some(route)
    }
}

#[cfg(test)]
mod tests {
    use super::{History, Nav, Route, agent_fallback, fallback};
    use crate::snapshot_query::fixture::Fixture;
    use skillbinder_proto::{
        AgentOption, PluginId, PluginsSnapshot, SameSlug, SkillId, WorkspaceId,
    };

    fn agent(id: &str, global: &str, yours: bool) -> AgentOption {
        AgentOption {
            id: id.to_owned(),
            display_name: id.to_owned(),
            workspace_skills_dir: ".agents/skills".to_owned(),
            other_workspace_dirs: Vec::new(),
            global_skills_dir: Some(global.to_owned()),
            resolved_skills_dir: Some(global.to_owned()),
            other_global_dirs: Vec::new(),
            same_slug: SameSlug::Unknown,
            detected: yours,
            chosen: yours,
            asked: yours,
        }
    }

    #[test]
    fn the_app_starts_on_library() {
        assert_eq!(Route::default(), Route::Library);
    }

    #[test]
    fn pages_whose_workspace_or_agents_are_gone_open_library() {
        let snapshot = Fixture::new().workspace("app", &[".agents/skills"]).build();
        let workspace = |name: &str| Route::Workspace(WorkspaceId(name.to_owned()));
        assert_eq!(fallback(&snapshot, workspace("app")), workspace("app"));
        assert_eq!(fallback(&snapshot, workspace("gone")), Route::Library);
        assert_eq!(
            fallback(&snapshot, Route::Agent("cursor".to_owned())),
            Route::Library
        );
        assert_eq!(fallback(&snapshot, Route::Universal), Route::Library);
        assert_eq!(fallback(&snapshot, Route::Sync), Route::Sync);
    }

    #[test]
    fn a_skills_page_opens_library_once_a_loaded_library_lacks_the_skill() {
        let mut snapshot = Fixture::new().skill("pdf", "Read PDFs.", None).build();
        let page = |slug: &str| Route::Skill(SkillId(slug.to_owned()));
        assert_eq!(fallback(&snapshot, page("pdf")), page("pdf"));
        assert_eq!(fallback(&snapshot, page("gone")), Route::Library);
        snapshot.library = None;
        assert_eq!(fallback(&snapshot, page("pdf")), page("pdf"));
    }

    #[test]
    fn pages_whose_plugin_or_plugin_skill_is_gone_fall_back() {
        let mut snapshot = Fixture::new().build();
        let fstack = PluginId("fstack".to_owned());
        let page = Route::Plugin(fstack.clone());
        let skill = |slug: &str| Route::PluginSkill(fstack.clone(), slug.to_owned());
        // Until the first read lands, nothing is known to be gone.
        assert!(snapshot.plugins.reading);
        assert_eq!(fallback(&snapshot, page.clone()), page);
        assert_eq!(fallback(&snapshot, skill("tdd")), skill("tdd"));
        snapshot.plugins = PluginsSnapshot {
            reading: false,
            ..PluginsSnapshot::default()
        };
        assert_eq!(fallback(&snapshot, page.clone()), Route::Library);
        assert_eq!(fallback(&snapshot, skill("tdd")), Route::Library);
        let listed = Fixture::new().plugin("fstack", &["tdd"], false).build();
        assert_eq!(fallback(&listed, page.clone()), page);
        assert_eq!(fallback(&listed, skill("tdd")), skill("tdd"));
        assert_eq!(fallback(&listed, skill("gone")), page);
    }

    #[test]
    fn pages_of_agents_no_longer_yours_open_library() {
        let agents = [
            agent("codex", "/home/.agents/skills", true),
            agent("claude-code", "/home/.claude/skills", true),
            agent("cursor", "/home/.cursor/skills", false),
        ];
        let fallback = |route| agent_fallback(&agents, "/home", route);
        let page = |id: &str| Route::Agent(id.to_owned());
        assert_eq!(fallback(page("claude-code")), page("claude-code"));
        assert_eq!(fallback(page("codex")), Route::Universal);
        assert_eq!(fallback(page("cursor")), Route::Library);
        assert_eq!(fallback(Route::Universal), Route::Universal);
        let others = [agent("codex", "/home/.agents/skills", false)];
        assert_eq!(
            agent_fallback(&others, "/home", Route::Universal),
            Route::Library
        );
    }

    #[test]
    fn back_and_forward_walk_the_visited_routes() {
        let mut history = History::default();
        let library = Route::Library;
        history.push(Route::Sync);
        history.push(library.clone());
        assert_eq!(history.back(Route::Settings), Some(library.clone()));
        assert_eq!(history.back(library.clone()), Some(Route::Sync));
        assert_eq!(history.back(Route::Sync), None);
        assert_eq!(history.forward(Route::Sync), Some(library.clone()));
        assert_eq!(history.forward(library), Some(Route::Settings));
        assert_eq!(history.forward(Route::Settings), None);
    }

    #[test]
    fn workspace_pages_join_the_history() {
        let mut history = History::default();
        let workspace = Route::Workspace(WorkspaceId::new());
        history.push(Route::Library);
        history.push(Route::Universal);
        assert_eq!(history.back(workspace.clone()), Some(Route::Universal));
        assert_eq!(history.forward(Route::Universal), Some(workspace));
    }

    #[test]
    fn navigating_after_going_back_drops_the_forward_routes() {
        let mut history = History::default();
        history.push(Route::Library);
        history.back(Route::Sync);
        history.push(Route::Library);
        assert_eq!(history.forward(Route::Settings), None);
        assert_eq!(history.back(Route::Settings), Some(Route::Library));
    }

    #[test]
    fn going_to_the_same_page_keeps_the_history() {
        let mut nav = Nav::default();
        assert!(!nav.go(Route::Library));
        assert!(!nav.back());
        assert!(nav.go(Route::Sync));
        assert!(nav.back());
        assert_eq!(nav.route(), &Route::Library);
        assert!(nav.forward());
        assert_eq!(nav.route(), &Route::Sync);
        assert!(!nav.forward());
    }
}
