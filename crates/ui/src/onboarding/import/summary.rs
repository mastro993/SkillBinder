//! The summary card (O2, I12): the avatars of the Agents rows whose global skill directories hold
//! the found skills, up to four, and "N skills found in <agents>", in the Agents section's order.
//! Ignored skills are left out; when every found skill is ignored, it reads "No new skills found
//! in <agents> · K ignored", naming the agents that hold the ignored ones.

use crate::logos::reader_logo;
use crate::pages::import::found::found_skills;
use crate::pages::library::copies::{AgentRow, agent_rows};
use crate::shell::sidebar::count;
use rune::{El, row, text};
use rune_kit::Kit;
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::card_list::card_list;
use skillbinder_design::library::{AVATAR_LIMIT, ROW_GAP, ROW_PADDING_X, ROW_PADDING_Y};
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::text as style;
use skillbinder_proto::{AppSnapshot, Candidate, ScanSnapshot};
use std::collections::BTreeSet;

/// How many found skills not in library are offered and ignored, and the Agents rows that hold
/// the offered ones, or the ignored ones when none is offered.
pub(super) struct Summary {
    count: usize,
    ignored: usize,
    agents: Vec<AgentRow>,
}

impl Summary {
    /// The summary of `scan` over your agents, counting a skill with several versions once.
    pub(super) fn of(scan: &ScanSnapshot, snapshot: &AppSnapshot) -> Self {
        let (skipped, offered): (Vec<&Candidate>, Vec<&Candidate>) = scan
            .candidates
            .iter()
            .filter(|candidate| candidate.in_library().is_none())
            .partition(|candidate| snapshot.ignored.contains_key(&candidate.key));
        let named = if offered.is_empty() {
            &skipped
        } else {
            &offered
        };
        let readers: BTreeSet<&str> = named
            .iter()
            .flat_map(|candidate| &candidate.locations)
            .flat_map(|location| &location.global_agents)
            .map(String::as_str)
            .collect();
        let mut agents = agent_rows(&snapshot.agents, &snapshot.home);
        agents.retain(|row| row.ids.iter().any(|id| readers.contains(id.as_str())));
        Self {
            count: found_skills(&offered).len(),
            ignored: found_skills(&skipped).len(),
            agents,
        }
    }

    /// Whether any found skill is offered; with none, every found skill is ignored (I12).
    pub(super) fn offers(&self) -> bool {
        self.count > 0
    }

    /// "N skills found in <agents>", or "No new skills found in <agents> · K ignored" when every
    /// found skill is ignored; in your agents when no Agents row holds them, such as skills
    /// reached only through a link.
    pub(super) fn text(&self) -> String {
        let names: Vec<&str> = self.agents.iter().map(|row| row.name.as_str()).collect();
        let place = if names.is_empty() {
            "your agents".to_owned()
        } else {
            names.join(", ")
        };
        match self.count {
            0 => format!(
                "No new skills found in {place} · {} ignored",
                count(self.ignored)
            ),
            1 => format!("1 skill found in {place}"),
            found => format!("{} skills found in {place}", count(found)),
        }
    }
}

/// The summary card of `scan`, one row.
pub(super) fn card(scan: &ScanSnapshot, snapshot: &AppSnapshot, k: &Kit) -> El {
    let summary = Summary::of(scan, snapshot);
    let logos: Vec<Logo> = summary
        .agents
        .iter()
        .map(|row| reader_logo(&row.reader))
        .collect();
    let line = text(summary.text())
        .key("onboarding-summary-text")
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .wrap()
        .grow(1.0)
        .min_w(0.0);
    let line = row()
        .w_full()
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_center()
        .child(avatar_stack(&logos, AVATAR_LIMIT, k.c.page, k.c.page, k))
        .child(line);
    card_list([line], k).key("onboarding-summary")
}
