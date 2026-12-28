//! Settings › Agents (design S1, S2, P4): one row per Agents row of every agent found, chosen or
//! not, Universal first, then the MCP server ([`mcp`]). Each row has the logo, the name, the
//! folder or Universal's agents, and a switch. Turning one on applies the active preset to it
//! under the progress strip, which keeps every switch disabled until it ends; turning one off
//! saves at once, and its row reads "Its skills stay in place." in place of its folder until the
//! app quits. An agent never on keeps its folder line.

pub(super) mod mcp;
#[cfg(test)]
mod tests;

use super::SettingsPage;
use super::catalog::{Group, SettingRow, caption};
use super::library::folder_line;
use crate::agent_choice::{turn_off, turn_on};
use crate::logos::reader_logo;
use crate::pages::library::copies::{AgentRow, Reader, found_rows, shown_dir};
use crate::state::State;
use rune::El;
use rune_kit::{Kit, Switch};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::opacity;
use std::collections::BTreeSet;

const DESCRIPTION: &str = "SkillBinder adds and removes skills only in the agents turned on.";
const TURNED_OFF: &str = "Its skills stay in place.";
const NONE_FOUND: &str = "No agents found on this computer.";

/// What a row reads under its name.
#[derive(Debug, Eq, PartialEq)]
enum Detail {
    Folder(String),
    /// Universal's agents, or that the skills stay.
    Words(String),
}

/// `row`'s folder, or Universal's agents, unless its agents were turned off since launch.
fn detail(row: &AgentRow, on: bool, turned_off: &BTreeSet<String>, home: &str) -> Detail {
    if !on && turned_off.contains(&row.dir) {
        return Detail::Words(TURNED_OFF.to_owned());
    }
    match &row.reader {
        Reader::Universal(names) => Detail::Words(names.join(", ")),
        Reader::Agent(_) => Detail::Folder(shown_dir(&row.dir, home)),
    }
}

/// The key of a row. Not `settings-agent-universal`: that is the registry's own Universal agent.
fn key(row: &AgentRow) -> String {
    match &row.reader {
        Reader::Universal(_) => "settings-agents-universal".to_owned(),
        Reader::Agent(id) => format!("settings-agent-{id}"),
    }
}

/// One row per found agent, or the line saying no agent was found, then the MCP server.
pub(super) fn groups(s: &State, page: &SettingsPage, k: &Kit) -> Vec<Group> {
    let rows = found_rows(&s.snapshot.agents, &s.snapshot.home);
    let switches = Group {
        description: Some(DESCRIPTION.to_owned()),
        empty: Some(caption("settings-agents-none", NONE_FOUND, k)),
        ..Group::new(rows.into_iter().map(|row| setting(s, row, k)).collect())
    };
    let mcp = mcp::group(page, k);
    [switches].into_iter().chain(mcp).collect()
}

/// `logo` before a row's name.
fn avatar(logo: Logo, k: &Kit) -> El {
    avatar_stack(&[logo], 1, k.c.page, k.c.page, k)
}

fn setting(s: &State, row: AgentRow, k: &Kit) -> SettingRow {
    let on = row.chosen(&s.snapshot.agents);
    let key = key(&row);
    let setting = SettingRow::new(key.as_str(), row.name.as_str())
        .leading(avatar(reader_logo(&row.reader), k))
        .keywords(&["agent", "skill folder"]);
    let setting = match detail(&row, on, &s.agents_turned_off, &s.snapshot.home) {
        Detail::Folder(folder) => {
            let line = folder_line(format!("{key}-detail"), &folder, k);
            setting.line(folder, line)
        }
        Detail::Words(words) => setting.detail(words),
    };
    let blocked = s.gate.blocked(&s.snapshot);
    let switch = Switch::new(on)
        .key(format!("{key}-switch"))
        .label(row.name.as_str())
        .hide_label()
        .on_toggle(move |s: &mut State| match on {
            true => turn_off(s, &row),
            false => turn_on(s, vec![row.clone()]),
        })
        .build(k);
    // Not Kit's own disabled, which would lose the focus of the switch that started the change.
    let shown = match blocked {
        true => switch.aria_disabled(true).opacity(opacity::DISABLED),
        false => switch,
    };
    setting.control(shown)
}
