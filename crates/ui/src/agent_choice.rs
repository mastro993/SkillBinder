//! Turning agents on and off, for Settings' switches and the new agent notice (ADR 0012). Turning
//! them on is a blocking change under the progress strip, since it applies the active preset to
//! them; turning one off, or leaving it off, leaves its skills in place.

use crate::activity::{Activity, Landing};
use crate::pages::library::copies::AgentRow;
use crate::short_work;
use crate::state::State;
use crate::strip::block;
use std::collections::BTreeSet;

/// Turns on the agents of `rows`, unless anything blocks. The strip ends in the toast naming them.
pub(crate) fn turn_on(s: &mut State, rows: Vec<AgentRow>) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let dirs = dirs(&rows);
    s.agents_turned_off.retain(|dir| !dirs.contains(dir));
    let agents = rows.into_iter().map(|row| row.name).collect();
    let client = s.svc.client.clone();
    let turning_on = async move {
        client.set_agents_chosen(dirs, true).await?;
        Ok(Landing::default())
    };
    block(s, Activity::TurningOn { agents }, turning_on, |_, _| {});
}

/// Turns the agents of `row` off at once, unless anything blocks.
pub(crate) fn turn_off(s: &mut State, row: &AgentRow) {
    let dir = row.dir.clone();
    let client = s.svc.client.clone();
    let off = BTreeSet::from([dir.clone()]);
    let saving = async move { client.set_agents_chosen(off, false).await };
    if short_work::run(s, saving, |_, _| {}) {
        s.agents_turned_off.insert(dir);
    }
}

/// Saves that the agents reading `dirs` were asked about and stay off. It runs beside any change
/// in flight, since it writes no copy; a refusal shows in the error notice.
pub(crate) fn leave_off(s: &State, dirs: BTreeSet<String>) {
    let client = s.svc.client.clone();
    let saving = async move { client.set_agents_chosen(dirs, false).await };
    short_work::ask(s, saving, |s, saved, _| {
        if let Err(error) = saved {
            s.show_error(error);
        }
    });
}

/// The global skill directories of `rows`.
pub(crate) fn dirs(rows: &[AgentRow]) -> BTreeSet<String> {
    rows.iter().map(|row| row.dir.clone()).collect()
}
