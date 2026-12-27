//! The Choose your agents step (design A1 to A3, P3): the lead and one tile per Agents row of every
//! agent found, Universal first, all ticked until the choice is saved; Continue saves it, ticked
//! or not, and opens the import. With no agent found it says SkillBinder will ask when it finds
//! one.

#[cfg(test)]
mod tests;

use super::view::{StepView, button, lead};
use super::{Place, edit, shown, still};
use crate::logos::{agent_logo, reader_logo};
use crate::pages::library::copies::{AgentRow, Reader, found_rows, shown_dir};
use crate::short_work;
use crate::state::State;
use rune::{El, col, row, text};
use rune_kit::{ButtonVariant, Kit};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::logo::Logo;
use skillbinder_design::select_tile::SelectTile;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::AppSnapshot;
use std::collections::BTreeSet;

const LEAD: &str = "SkillBinder adds and removes skills only in the agents you choose. You can \
                    change this later in Settings.";
const NONE_FOUND: &str =
    "No agents found on this computer. SkillBinder will ask when it finds one.";
/// Tiles per row; Universal spans them all (design A2, P6).
const COLUMNS: usize = 3;
/// How many of Universal's members its logo stack shows.
const MEMBERS: usize = 3;

/// The rows a saved choice leaves unticked: those none of whose agents is yours. Before the
/// choice is saved every row is ticked.
fn saved_unticked(rows: &[AgentRow], snapshot: &AppSnapshot, saved: bool) -> BTreeSet<String> {
    rows.iter()
        .filter(|row| saved && !row.chosen(&snapshot.agents))
        .map(|row| row.dir.clone())
        .collect()
}

/// The rows the step at `place` shows unticked: what the user unticked, else the saved choice.
fn unticked(s: &State, rows: &[AgentRow], place: &Place) -> BTreeSet<String> {
    let window = s.window.as_ref();
    let toggled = window.and_then(|window| window.onboarding.unticked.clone());
    toggled.unwrap_or_else(|| saved_unticked(rows, &s.snapshot, place.settled()))
}

/// What Continue saves: every row's global skill directory shown, and those ticked.
fn choice(rows: &[AgentRow], unticked: &BTreeSet<String>) -> (BTreeSet<String>, BTreeSet<String>) {
    let shown: BTreeSet<String> = rows.iter().map(|row| row.dir.clone()).collect();
    let chosen = shown.difference(unticked).cloned().collect();
    (shown, chosen)
}

/// The step at `place`; gone back to once the choice was saved, its tiles show that choice.
pub(super) fn view(s: &State, place: &Place, k: &Kit) -> StepView {
    let rows = found_rows(&s.snapshot.agents, &s.snapshot.home);
    let body = if rows.is_empty() {
        vec![lead(NONE_FOUND, k)]
    } else {
        let unticked = unticked(s, &rows, place);
        vec![lead(LEAD, k), grid(&rows, &unticked, &s.snapshot.home, k)]
    };
    StepView {
        title: "Choose your agents",
        wide: true,
        body,
        leading: None,
        actions: vec![button(
            "Continue",
            "onboarding-next",
            ButtonVariant::Submit,
            still(s),
            save,
            k,
        )],
    }
}

/// [`COLUMNS`] columns of tiles, Universal spanning them all. The frame scrolls the step when they
/// do not fit, so the grid itself never scrolls (design A4).
fn grid(rows: &[AgentRow], unticked: &BTreeSet<String>, home: &str, k: &Kit) -> El {
    let tile = |row: &AgentRow| tile(row, !unticked.contains(&row.dir), home, k);
    let (wide, others): (Vec<&AgentRow>, Vec<&AgentRow>) = rows
        .iter()
        .partition(|row| matches!(row.reader, Reader::Universal(_)));
    let wide = wide.into_iter().map(|universal| line([tile(universal)], 1));
    let others = others
        .chunks(COLUMNS)
        .map(|chunk| line(chunk.iter().map(|agent| tile(agent)), COLUMNS));
    col()
        .key("onboarding-agents")
        .w_full()
        .gap(space::MD)
        .children(wide.chain(others))
}

/// One line of a grid of `columns` equal cells: `tiles`, then the room of those it lacks.
pub(super) fn line(tiles: impl IntoIterator<Item = El>, columns: usize) -> El {
    let tiles = tiles.into_iter().map(Some).chain(std::iter::repeat(None));
    let cells = tiles
        .take(columns)
        .map(|tile| row().grow(1.0).min_w(0.0).children(tile));
    row().w_full().gap(space::MD).children(cells)
}

/// The tile of `row`, whose global skill directory, shown inside `home`, is chosen when `chosen`:
/// the agent's logo, or Universal's first members' in a stack, then its name and its folder, or
/// Universal's agents, in muted text, whose whole list the tooltip shows once it is cut short.
fn tile(row: &AgentRow, chosen: bool, home: &str, k: &Kit) -> El {
    let (key, logos, detail, font) = match &row.reader {
        Reader::Universal(names) => {
            let logos: Vec<Logo> = row
                .ids
                .iter()
                .take(MEMBERS)
                .map(|id| agent_logo(id))
                .collect();
            // Not `onboarding-agent-universal`: that is the registry's own Universal agent.
            let key = "onboarding-agents-universal".to_owned();
            (key, logos, names.join(", "), style::CAPTION)
        }
        Reader::Agent(id) => (
            format!("onboarding-agent-{id}"),
            vec![reader_logo(&row.reader)],
            shown_dir(&row.dir, home),
            style::MONO_SM,
        ),
    };
    let line = text(detail.as_str())
        .key(format!("{key}-detail"))
        .font(font)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0);
    let line = match &row.reader {
        Reader::Universal(_) => line.help(detail.as_str()),
        Reader::Agent(_) => line,
    };
    let dir = row.dir.clone();
    SelectTile::checkbox(key, row.name.as_str(), chosen)
        .media(avatar_stack(&logos, MEMBERS, k.c.page, k.c.page, k))
        .detail(line, detail)
        .on_select(move |s: &mut State| toggle(s, &dir))
        .build(k)
}

/// Ticks or unticks the row reading `dir`.
fn toggle(s: &mut State, dir: &str) {
    let Some(place) = shown(s).filter(|_| !still(s)) else {
        return;
    };
    let rows = found_rows(&s.snapshot.agents, &s.snapshot.home);
    let mut unticked = unticked(s, &rows, &place);
    if !unticked.remove(dir) {
        unticked.insert(dir.to_owned());
    }
    edit(s, |frame| frame.unticked = Some(unticked));
}

/// Continue: saves the choice, ticked or not.
fn save(s: &mut State) {
    let Some(place) = shown(s) else {
        return;
    };
    let rows = found_rows(&s.snapshot.agents, &s.snapshot.home);
    let (offered, chosen) = choice(&rows, &unticked(s, &rows, &place));
    let client = s.svc.client.clone();
    let saving = async move { client.choose_agents(offered, chosen).await };
    short_work::run(s, saving, |s, result| {
        if result.is_ok() {
            saved(s);
        }
    });
}

/// The choice was saved: the frame moves on, to an import that scans again.
fn saved(s: &mut State) {
    edit(s, |frame| {
        frame.back_to = None;
        frame.unticked = None;
        frame.import = None;
    });
}
