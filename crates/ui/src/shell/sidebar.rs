//! The sidebar: Explore and Library, your workspaces, your agents, then Sync and Settings. Its
//! presets, section folding, resizing, and icons return when the shell ports (ADR 0044).

use crate::pages::agents::skills::{UNIVERSAL, agent_name, split_universal, your_agents};
use crate::state::{Route, State};
use rune::{El, Tx, col, el};
use rune_kit::{Kit, Sidebar, SidebarRow, SidebarSection};
use skillbinder_design::HEADER_HEIGHT;

pub(super) fn view(s: &State, route: &Route, k: &Kit) -> El {
    let snapshot = &s.snapshot;
    let skills = snapshot
        .library
        .as_ref()
        .map_or(0, |library| library.library.skills.len());
    let workspaces = snapshot.workspaces.iter().map(|workspace| {
        let target = Route::Workspace(workspace.id.clone());
        nav_row(
            &workspace.name,
            format!("nav-workspace-{}", workspace.id),
            target,
            route,
            k,
        )
    });
    let (universal, others) = split_universal(your_agents(&snapshot.agents), &snapshot.home);
    let universal = (!universal.is_empty()).then(|| {
        nav_row(
            UNIVERSAL,
            "nav-universal".to_owned(),
            Route::Universal,
            route,
            k,
        )
    });
    let agents = others.into_iter().map(|agent| {
        let target = Route::Agent(agent.id.clone());
        let name = agent_name(agent, &snapshot.home);
        nav_row(&name, format!("nav-agent-{}", agent.id), target, route, k)
    });
    let library = SidebarRow::new("Library")
        .detail(skills.to_string())
        .selected(route == &Route::Library)
        .on_select(go(Route::Library))
        .build(k)
        .key("nav-library");
    let sidebar = Sidebar::new()
        .label("Pages")
        .child(nav_row(
            "Explore",
            "nav-explore".to_owned(),
            Route::Explore,
            route,
            k,
        ))
        .child(library)
        .section(SidebarSection::new("Workspaces").rows(workspaces))
        .section(SidebarSection::new("Agents").rows(universal.into_iter().chain(agents)))
        .footer(nav_row(
            "Sync",
            "nav-sync".to_owned(),
            Route::Sync,
            route,
            k,
        ))
        .footer(nav_row(
            "Settings",
            "nav-settings".to_owned(),
            Route::Settings,
            route,
            k,
        ))
        .build(k);
    col()
        .key("sidebar")
        .w(snapshot.preferences.sidebar_width)
        .h_full()
        .fill(k.c.bg_deep)
        // The traffic lights sit over the bar at its top, which moves the window.
        .child(el().w_full().h(HEADER_HEIGHT).window_drag())
        .child(sidebar.grow(1.0).min_h(0.0))
}

/// A row that opens `target`, selected while it shows.
fn nav_row(name: &str, key: String, target: Route, route: &Route, k: &Kit) -> El {
    SidebarRow::new(name)
        .selected(route == &target)
        .on_select(go(target))
        .build(k)
        .key(key)
}

fn go(target: Route) -> impl Fn(&mut State, &mut Tx) + 'static {
    move |s, _| s.navigate(|nav| nav.go(target.clone()))
}
