use crate::pages::agents::skills::{split_universal, your_agents};
use skillbinder_proto::{AgentOption, AppSnapshot, SkillId, WorkspaceId};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Route {
    Explore,
    #[default]
    Library,
    Skill(SkillId),
    Workspace(WorkspaceId),
    /// One of your agents' page, by registry id.
    Agent(String),
    Universal,
    Sync,
    Settings,
}

fn fallback(snapshot: &AppSnapshot, route: Route) -> Route {
    match route {
        Route::Workspace(id) if !snapshot.workspaces.iter().any(|w| w.id == id) => Route::Library,
        route => agent_fallback(&snapshot.agents, &snapshot.home, route),
    }
}

/// Where arriving at `route` lands: a deleted skill's page opens Library, and other pages follow
/// [`fallback`].
fn arrival(snapshot: &AppSnapshot, route: Route) -> Route {
    let has_skill = |id: &SkillId| {
        let library = snapshot.library.as_ref();
        library.is_some_and(|library| library.library.skills.iter().any(|skill| &skill.id == id))
    };
    match route {
        Route::Skill(id) if !has_skill(&id) => Route::Library,
        route => fallback(snapshot, route),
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

    /// Leaves a page whose subject `snapshot` no longer has, as [`fallback`] says.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        self.route = fallback(snapshot, self.route.clone());
    }

    /// Lands on the page just stepped to, as [`arrival`] says.
    pub(crate) fn arrive(&mut self, snapshot: &AppSnapshot) {
        self.route = arrival(snapshot, self.route.clone());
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
    use skillbinder_proto::{AgentOption, SameSlug, WorkspaceId};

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
