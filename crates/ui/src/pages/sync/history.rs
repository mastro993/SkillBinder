//! History (Y6): the library's published changes, read a page of 50 at a time (A3), again from
//! the newest whenever the library's commit moves, and the changes that move added flash once.

mod view;

pub(super) use view::view;

use super::{days, page};
use crate::flash::Flash;
use crate::short_work;
use crate::state::State;
use rune::machine::Attempt;
use skillbinder_proto::{AppResult, SyncChange, SyncHistory};
use std::collections::BTreeSet;

/// The pages of History read so far, and which changes are open.
#[derive(Default)]
pub(super) struct History {
    /// The library commit the pages were read at, once a read for it answered.
    read_at: Option<Option<String>>,
    /// The first page being read, and the library commit it is read at.
    reading: Option<(Attempt, Option<String>)>,
    /// The next page being read, by Show more.
    more: Option<Attempt>,
    changes: Vec<SyncChange>,
    /// The commit the next page starts after, while older changes remain.
    next: Option<String>,
    /// The open changes, by commit.
    open: BTreeSet<String>,
    /// The changes the last move of the library's commit added.
    fresh: Option<(BTreeSet<String>, Flash)>,
}

impl History {
    /// Forgets the flash, so coming back to the page does not play it again.
    pub(super) fn leave(&mut self) {
        self.fresh = None;
    }

    /// The commit the shown pages, or the one being read, are of.
    fn at(&self) -> Option<&Option<String>> {
        let reading = self.reading.as_ref().map(|(_, at)| at);
        reading.or(self.read_at.as_ref())
    }
}

/// Reads the first page again when the library's commit moved since it was read.
pub(super) fn follow(s: &mut State) {
    let head = s.snapshot.sync.head.clone();
    let moved = |page: &mut super::SyncPage| page.history.at() != Some(&head);
    if !page(s).is_some_and(moved) {
        return;
    }
    let attempt = s.attempts.next();
    if let Some(page) = page(s) {
        page.history.reading = Some((attempt, head));
        page.history.more = None;
        read(s, attempt, None);
    }
}

/// Reads the page after `before`, or the first page without it.
fn read(s: &State, attempt: Attempt, before: Option<String>) {
    let client = s.svc.client.clone();
    let reading = async move { client.sync_history(before, days::PAGE).await };
    short_work::ask(s, reading, move |s, result, _| landed(s, attempt, result));
}

/// Shows the page read by `attempt`: Show more's after the others, a first page in their place.
/// A page read for a commit the library has left since is dropped.
fn landed(s: &mut State, attempt: Attempt, result: AppResult<SyncHistory>) {
    let Some(window) = &mut s.window else {
        return;
    };
    let history = &mut window.pages.sync.history;
    let first = history.reading.take_if(|(waiting, _)| *waiting == attempt);
    let more = history.more.take_if(|waiting| *waiting == attempt);
    if first.is_none() && more.is_none() {
        return;
    }
    // A read answered before, even with no change, so whatever this one brings is new.
    let answered = history.read_at.is_some();
    let is_first = first.is_some();
    if let Some((_, at)) = first {
        // A failed read is not retried until the library's commit moves again.
        history.read_at = Some(at);
    }
    let page = match result {
        Ok(page) => page,
        Err(error) => {
            window.error = Some(error);
            return;
        }
    };
    if is_first {
        let fresh = days::fresh(answered, &history.changes, &page.changes);
        if !fresh.is_empty() {
            let last = history.fresh.take().map(|(_, flash)| flash);
            history.fresh = Some((fresh, Flash::after(last.as_ref(), None)));
        }
        history.changes = page.changes;
    } else {
        history.changes.extend(page.changes);
    }
    history.next = page.next;
}

/// Reads the next page, as Show more does.
fn show_more(s: &mut State) {
    let attempt = s.attempts.next();
    let Some(page) = page(s) else {
        return;
    };
    let history = &mut page.history;
    if history.more.is_some() || history.reading.is_some() {
        return;
    }
    let Some(next) = history.next.clone() else {
        return;
    };
    history.more = Some(attempt);
    read(s, attempt, Some(next));
}

/// Opens the change `commit` in place, or closes it.
fn toggle(s: &mut State, commit: &str) {
    if let Some(page) = page(s)
        && !page.history.open.remove(commit)
    {
        page.history.open.insert(commit.to_owned());
    }
}

#[cfg(test)]
impl History {
    /// Whether a page is being read.
    pub(super) fn reads(&self) -> bool {
        self.reading.is_some() || self.more.is_some()
    }
}

/// Answers the read that runs with `result`, as the engine would, for a test's own changes.
#[cfg(test)]
pub(super) fn answer(s: &mut State, result: AppResult<SyncHistory>) {
    let waiting = page(s).and_then(|page| {
        let history = &page.history;
        let first = history.reading.as_ref().map(|(attempt, _)| *attempt);
        first.or(history.more)
    });
    let Some(attempt) = waiting else {
        panic!("History reads nothing");
    };
    landed(s, attempt, result);
}
