//! The sidebar Agents section: Universal first, then your other agents alphabetically,
//! each opening its own page.

use super::controls::agent_icon;
use super::library_copies::{AgentRow, Reader, agent_rows};
use super::library_targets::sharing;
use super::sidebar_row::{RowIcon, activate, count, row};
use super::snapshot_query::{agent_plugin_skills, page_skills};
use super::{NativeView, Route};
use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, Context, ElementId, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use skillbinder_design::icon;
use skillbinder_design::sidebar::ROW_GAP;
use skillbinder_proto::{AppSnapshot, PresetId, SidebarSection};

impl NativeView {
    pub(super) fn render_agents(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let preset = self.active_preset_id();
        let rows: Vec<AnyElement> = counted_rows(&self.snapshot, preset.as_ref())
            .into_iter()
            .map(|(agent, skills)| {
                let (id, icon, route): (ElementId, Icon, Route) = match &agent.reader {
                    Reader::Universal(_) => {
                        ("agents-universal".into(), icon("layers"), Route::Universal)
                    }
                    Reader::Agent(id) => (
                        format!("agent-{id}").into(),
                        agent_icon(id),
                        Route::Agent(id.clone()),
                    ),
                };
                self.render_agent_row(id, icon, agent.name, route, skills, cx)
            })
            .collect();
        // The section is hidden while you have no agents.
        if rows.is_empty() {
            return None;
        }
        let items = rows.len();
        let section = div()
            .flex()
            .flex_col()
            .child(self.section_header(SidebarSection::Agents, "Agents", None, false, cx))
            .children(
                self.section_rows(
                    SidebarSection::Agents,
                    items,
                    div()
                        .id("sidebar-agents")
                        .flex()
                        .flex_col()
                        .gap(px(ROW_GAP))
                        .children(rows),
                ),
            );
        Some(section)
    }

    fn render_agent_row(
        &self,
        id: impl Into<ElementId>,
        icon: Icon,
        name: String,
        route: Route,
        skills: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.route == route;
        activate(
            row(
                id,
                RowIcon::Glyph(Box::new(icon)),
                None,
                name.clone(),
                selected,
                cx,
            ),
            name,
            cx,
            move |view, window, cx| view.navigate(route.clone(), window, cx),
        )
        .child(count(skills, selected))
        .into_any_element()
    }
}

/// The Agents rows, each with the number of skills its page lists as on there through the active
/// `preset`: library skills, and an agent's plugin skills (A18).
fn counted_rows(snapshot: &AppSnapshot, preset: Option<&PresetId>) -> Vec<(AgentRow, usize)> {
    let rows = agent_rows(&snapshot.agents, &snapshot.home);
    rows.iter()
        .map(|row| {
            let skills = page_skills(snapshot, preset, &sharing(row, &rows)).len();
            let loaded = match &row.reader {
                Reader::Agent(id) => agent_plugin_skills(snapshot, id).len(),
                Reader::Universal(_) => 0,
            };
            (row.clone(), skills + loaded)
        })
        .collect()
}

#[cfg(test)]
mod tests;
