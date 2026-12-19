//! Navigable routes, the window's place among them, and the in-memory back/forward history.

use crate::pages::agents::skills::{split_universal, your_agents};
use skillbinder_proto::{AgentOption, AppSnapshot, SkillId, WorkspaceId};

/// A navigable page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Route {
    /// The catalog and search, the sidebar's first row; the app still opens on Library.
    Explore,
    #[default]
    Library,
    /// A library skill's page, with its files: `skill/{id}`.
    Skill(SkillId),
    /// A workspace's page: `workspace/{id}`.
    Workspace(WorkspaceId),
    /// One of your agents' page, by registry id: `agent/{id}`.
    Agent(String),
    /// The page of the universal agents together, which read `~/.agents/skills`:
    /// `agents/universal`.
    Universal,
    Sync,
    Settings,
}

/// The page `snapshot` shows for `route`: a removed workspace's page opens Library; an agent's
/// or Universal's page follows [`agent_fallback`].
fn fallback(snapshot: &AppSnapshot, route: Route) -> Route {
    match route {
        Route::Workspace(id) if !snapshot.workspaces.iter().any(|w| w.id == id) => Route::Library,
        route => agent_fallback(&snapshot.agents, &snapshot.home, route),
    }
}

/// Where an agent's or Universal's page goes once `agents` no longer lists it: a universal
/// agent's page becomes Universal's, and the page of an agent that is no longer yours, or
/// Universal's with no universal agent left, opens Library, as a removed workspace's does.
fn agent_fallback(agents: &[AgentOption], home: &str, route: Route) -> Route {
    let (universal, others) = split_universal(your_agents(agents), home);
    match route {
        Route::Agent(id) if universal.iter().any(|agent| agent.id == id) => Route::Universal,
        Route::Agent(id) if !others.iter().any(|agent| agent.id == id) => Route::Library,
        Route::Universal if universal.is_empty() => Route::Library,
        route => route,
    }
}

/// The window's page, and the pages behind and ahead of it.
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

    /// Goes back a page, returning whether there was one.
    pub(crate) fn back(&mut self) -> bool {
        let back = self.history.back(self.route.clone());
        self.arrive(back)
    }

    /// Goes forward a page, returning whether there was one.
    pub(crate) fn forward(&mut self) -> bool {
        let forward = self.history.forward(self.route.clone());
        self.arrive(forward)
    }

    /// Leaves a page whose subject `snapshot` no longer has, as [`fallback`] says.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        self.route = fallback(snapshot, self.route.clone());
    }

    fn arrive(&mut self, route: Option<Route>) -> bool {
        route.map(|route| self.route = route).is_some()
    }
}

/// Routes behind and ahead of the current one.
#[derive(Default)]
struct History {
    back: Vec<Route>,
    forward: Vec<Route>,
}

impl History {
    /// Records leaving `from` for a new destination, which discards the forward routes.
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
    use skillbinder_proto::{AgentOption, SameSlug, WorkspaceId};

    /// An agent reading `global`, one of your agents when `yours`.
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
