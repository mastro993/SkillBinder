//! The Agents section: Universal first, then your other agents by name (scoped pages, General 4
//! and D5), each with its monochrome logo and the number of skills its page lists as on there:
//! the library skills the active preset holds for it, and its plugin skills.
//! A click opens its page. Without agents, the section does not show.

use super::{go, section as titled};
use crate::logos::mono_reader_logo;
use crate::pages::library::copies::{AgentRow, Reader, agent_rows};
use crate::pages::library::targets::sharing;
use crate::presets::active_preset;
use crate::snapshot_query::{agent_plugin_skills, agent_skills};
use crate::state::{Route, State};
use rune::El;
use rune_kit::{Kit, SidebarRow, SidebarSection};
use skillbinder_design::tokens::icon as glyph;
use skillbinder_proto::{AppSnapshot, SidebarSection as Section};

pub(super) fn section(s: &State, route: &Route, k: &Kit) -> Option<SidebarSection> {
    let snapshot = &s.snapshot;
    let rows = agent_rows(&snapshot.agents, &snapshot.home);
    if rows.is_empty() {
        return None;
    }
    let drawn: Vec<El> = rows
        .iter()
        .map(|row| agent_row(snapshot, row, &rows, route, k))
        .collect();
    Some(titled(s, "Agents", Section::Agents, false).rows(drawn))
}

fn agent_row(
    snapshot: &AppSnapshot,
    row: &AgentRow,
    rows: &[AgentRow],
    route: &Route,
    k: &Kit,
) -> El {
    let (target, key) = match &row.reader {
        Reader::Universal(_) => (Route::Universal, "nav-universal".to_owned()),
        Reader::Agent(id) => (Route::Agent(id.clone()), format!("nav-agent-{id}")),
    };
    let selected = route == &target;
    let ink = match selected {
        true => k.c.icon_base,
        false => k.c.icon_muted,
    };
    SidebarRow::new(row.name.as_str())
        .avatar(mono_reader_logo(&row.reader).el(glyph::MD, ink, false))
        .detail(super::rows::count(count(snapshot, row, rows)))
        .selected(selected)
        .on_select(go(target))
        .build(k)
        .key(key)
}

/// The skills the row's page lists as on there: those the active preset holds for its agents, or
/// for any agent reading the same directory, which share them, and an agent's plugin skills (A18).
fn count(snapshot: &AppSnapshot, row: &AgentRow, rows: &[AgentRow]) -> usize {
    let loaded = match &row.reader {
        Reader::Agent(id) => agent_plugin_skills(snapshot, id).len(),
        Reader::Universal(_) => 0,
    };
    let Some(active) = active_preset(snapshot) else {
        return loaded;
    };
    agent_skills(snapshot, &active.id, &sharing(row, rows)).len() + loaded
}
