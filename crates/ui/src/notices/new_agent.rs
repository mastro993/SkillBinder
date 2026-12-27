//! The new agent notice (design N1 to N5, P5): the found agents none of which is yours or was
//! asked about get one notice that lists them all and stays until answered. One agent gets Manage
//! and Not now; several get Manage all and Review…, which opens Settings with them off. Closing
//! counts as Not now, and every answer counts as asked for every agent listed.

#[cfg(test)]
mod tests;

use super::{Card, Closes, Notice, button, ready};
use crate::agent_choice::{dirs, leave_off, turn_on};
use crate::logos::reader_logo;
use crate::pages::library::copies::{AgentRow, found_rows};
use crate::pages::settings;
use crate::state::{State, WindowState};
use rune::{El, Tx};
use rune_kit::{ButtonVariant, Kit};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::library::AVATAR_LIMIT;
use skillbinder_design::logo::Logo;
use skillbinder_proto::AgentOption;
use std::collections::BTreeSet;

/// An answer to the notice.
#[derive(Clone, Copy)]
enum Answer {
    Manage,
    NotNow,
    Review,
}

/// The rows the window's notice asks about.
pub(super) fn waiting(s: &State, window: &WindowState) -> Vec<AgentRow> {
    match ready(s, window) {
        true => pending(
            &s.snapshot.agents,
            &s.snapshot.home,
            &window.notices.answered,
        ),
        false => Vec::new(),
    }
}

/// The found rows none of whose agents is yours or was asked about, less those `answered`.
fn pending(agents: &[AgentOption], home: &str, answered: &BTreeSet<String>) -> Vec<AgentRow> {
    let unasked = |row: &AgentRow| {
        let mut own = agents.iter().filter(|agent| row.ids.contains(&agent.id));
        own.all(|agent| !agent.chosen && !agent.asked)
    };
    let rows = found_rows(agents, home).into_iter();
    rows.filter(|row| !answered.contains(&row.dir) && unasked(row))
        .collect()
}

/// "Found <a>.", "Found <a> and <b>.", or "Found <a>, <b>, and N more." (N1).
fn found_line(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => format!("Found {one}."),
        [first, second] => format!("Found {first} and {second}."),
        [first, second, rest @ ..] => format!("Found {first}, {second}, and {} more.", rest.len()),
    }
}

fn question(several: bool) -> &'static str {
    match several {
        true => "Let SkillBinder manage their skills?",
        false => "Let SkillBinder manage its skills?",
    }
}

pub(super) fn view(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    let rows = waiting(s, window);
    if rows.is_empty() {
        return None;
    }
    let several = rows.len() > 1;
    let reply = |label, key, variant, answer| {
        let rows = rows.clone();
        let press = move |s: &mut State, tx: &mut Tx| reply(s, &rows, answer, tx);
        button(label, key, variant, press, k)
    };
    let (neutral, submit) = (ButtonVariant::Neutral, ButtonVariant::Submit);
    let buttons = match several {
        true => [
            reply("Review…", "agent-notice-review", neutral, Answer::Review),
            reply(
                "Manage all",
                "agent-notice-manage-all",
                submit,
                Answer::Manage,
            ),
        ],
        false => [
            reply("Not now", "agent-notice-not-now", neutral, Answer::NotNow),
            reply("Manage", "agent-notice-manage", submit, Answer::Manage),
        ],
    };
    let logos: Vec<Logo> = rows.iter().map(|row| reader_logo(&row.reader)).collect();
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    let ring = k.c.layer_01;
    let card = Card {
        notice: Notice::NewAgent,
        key: "agent-notice",
        media: Some(avatar_stack(&logos, AVATAR_LIMIT, ring, ring, k)),
        title: found_line(&names),
        line: question(several),
        buttons,
        // Review… leaves several agents off too, but nothing else on the notice says so (N2).
        closes: match several {
            true => Closes::Always,
            false => Closes::WhileHovered,
        },
    };
    let asked = dirs(&rows);
    Some(card.build(window, move |s| decline(s, asked.clone()), k))
}

/// Answers the notice for `rows`, unless a change blocks the app, when it keeps waiting.
fn reply(s: &mut State, rows: &[AgentRow], answer: Answer, tx: &mut Tx) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    match answer {
        Answer::Manage => {
            answered(s, dirs(rows));
            turn_on(s, rows.to_vec());
        }
        Answer::NotNow => decline(s, dirs(rows)),
        Answer::Review => {
            decline(s, dirs(rows));
            settings::show_agents(s, tx);
        }
    }
}

/// Not now, and closing the notice: the agents reading `dirs` stay off.
fn decline(s: &mut State, dirs: BTreeSet<String>) {
    answered(s, dirs.clone());
    leave_off(s, dirs);
}

fn answered(s: &mut State, dirs: BTreeSet<String>) {
    if let Some(window) = &mut s.window {
        window.notices.answered.extend(dirs);
    }
}
