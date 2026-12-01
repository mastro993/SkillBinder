//! One of your agents' page, or Universal's, on the shared skill list: only the library skills the
//! active preset holds for the agents reading that global skill directory (ADR 0007), as Library
//! rows, each with Delete, among the skills found in that directory that are not in library (ADR
//! 0036). The header draws the page's head, the active preset's chip, and Add
//! skill; every change on the page edits that preset. With no skill on or found it shows its empty
//! state.

mod head;
mod rows;

pub(super) use rows::AgentPageRow;

use super::agent_skills::{agent_name, split_universal, your_agents};
use super::controls::reader_logo;
use super::library_copies::AgentRow;
use super::skill_list::ListProfile;
use super::skill_picker::{Place, Resolved};
use super::{NativeView, Route};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Context, IntoElement, ParentElement, Styled, Window, div};
use skillbinder_design::{EmptyState, IconSize};
use skillbinder_proto::{AgentOption, CopyState, ManagedCopy, Skill};

impl NativeView {
    pub(super) fn render_agent(
        &self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.render_agent_page(Place::Agent(id.to_owned()), window, cx)
    }

    pub(super) fn render_universal(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.render_agent_page(Place::Universal, window, cx)
    }

    /// The page of `place`, an agent's or Universal's.
    fn render_agent_page(
        &self,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(Resolved::Agents { row, ids }) = Resolved::of(&self.snapshot, &place) else {
            return div().into_any_element();
        };
        self.render_skill_list(&ListProfile::Agents { place, row, ids }, window, cx)
    }

    /// The page's logo, "No skills on for <name>", and Add skill.
    pub(super) fn empty_agent(
        &self,
        place: &Place,
        row: &AgentRow,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let add = self.add_skill_button(place.clone(), "add-skill-empty", cx);
        EmptyState::new("agent-empty", format!("No skills on for {}", row.name))
            .media(logo(row, IconSize::Lg, cx))
            .action(add)
            .into_any_element()
    }
}

/// What `skill`'s row on `place`'s page, whose Agents row is `row`, shows beyond a Library row,
/// given the library's `copies`.
pub(super) fn agent_page_row<'a>(
    place: &'a Place,
    row: &'a AgentRow,
    skill: &Skill,
    copies: &[ManagedCopy],
) -> AgentPageRow<'a> {
    AgentPageRow {
        place,
        name: &row.name,
        edited: copies.iter().any(|copy| {
            copy.skill == skill.id
                && copy.directory == row.resolved
                && matches!(copy.state, CopyState::Edited { .. })
        }),
    }
}

/// `row`'s logo at `size`, bare: Universal's `layers` glyph, an agent's color art where it has
/// one, else its monochrome logo or the square terminal glyph, in the text color.
fn logo(row: &AgentRow, size: IconSize, cx: &App) -> AnyElement {
    div()
        .flex()
        .text_color(cx.theme().foreground)
        .child(reader_logo(&row.reader).element(size, false))
        .into_any_element()
}

/// Your agents reading `resolved`, other than `except`, in the Agents section's order.
fn readers<'a>(
    agents: &'a [AgentOption],
    resolved: &str,
    except: Option<&str>,
) -> Vec<&'a AgentOption> {
    your_agents(agents)
        .into_iter()
        .filter(|other| Some(other.id.as_str()) != except)
        .filter(|other| {
            other
                .resolved_skills_dir
                .as_ref()
                .or(other.global_skills_dir.as_ref())
                .is_some_and(|dir| dir == resolved)
        })
        .collect()
}

/// Where an agent's or Universal's page goes once `agents` no longer lists it: a universal
/// agent's page becomes Universal's, and the page of an agent that is no longer yours, or
/// Universal's with no universal agent left, opens Library, as a removed workspace's does.
pub(super) fn agent_fallback(agents: &[AgentOption], home: &str, route: Route) -> Route {
    let (universal, others) = split_universal(your_agents(agents), home);
    match route {
        Route::Agent(id) if universal.iter().any(|agent| agent.id == id) => Route::Universal,
        Route::Agent(id) if !others.iter().any(|agent| agent.id == id) => Route::Library,
        Route::Universal if universal.is_empty() => Route::Library,
        route => route,
    }
}

/// `agents` as the Agents section names them.
fn names(agents: &[&AgentOption], home: &str) -> Vec<String> {
    agents.iter().map(|agent| agent_name(agent, home)).collect()
}

#[cfg(test)]
mod tests;
