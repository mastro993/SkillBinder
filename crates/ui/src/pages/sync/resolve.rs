//! The side chosen for each skill changed on both sides (Y9), which Resolve…'s Sync, or the
//! status card's once every skill has one, merges with (ADR 0039).

use super::page;
use crate::state::State;
use skillbinder_proto::{Conflict, Side, VersionChoice};
use std::collections::BTreeMap;

/// The side chosen for each skill changed on both sides, by slug, for the conflicts it was made
/// for.
#[derive(Default)]
pub(super) struct Choices {
    /// Each conflict's slug and both sides' versions, as the choices were made for them.
    conflicts: Vec<(String, String, String)>,
    chosen: BTreeMap<String, VersionChoice>,
}

impl Choices {
    /// Forgets every choice once the skills changed on both sides are others, or either side of
    /// one holds another version, so a choice never applies to a version the user did not see.
    pub(super) fn follow(&mut self, conflicts: &[Conflict]) {
        let seen = |c: &Conflict| {
            let (local, remote) = (c.local.version.clone(), c.remote.version.clone());
            (c.slug.clone(), local, remote)
        };
        if !self
            .conflicts
            .iter()
            .cloned()
            .eq(conflicts.iter().map(seen))
        {
            self.conflicts = conflicts.iter().map(seen).collect();
            self.chosen.clear();
        }
    }

    /// Chooses `side` for `slug`, one of the `conflicts` shown.
    fn choose(&mut self, conflicts: &[Conflict], slug: &str, side: Side) {
        self.follow(conflicts);
        if let Some(conflict) = conflicts.iter().find(|conflict| conflict.slug == slug) {
            self.chosen.insert(slug.to_owned(), conflict.keep(side));
        }
    }

    pub(super) fn of(&self, slug: &str) -> Option<Side> {
        self.chosen.get(slug).map(|choice| choice.side)
    }

    /// Whether every one of `conflicts` has a choice.
    pub(super) fn complete(&self, conflicts: &[Conflict]) -> bool {
        !conflicts.is_empty() && conflicts.iter().all(|c| self.chosen.contains_key(&c.slug))
    }

    /// What a Sync answers `conflicts` with, while there are any; the engine refuses one that
    /// leaves a skill without a side, or was chosen between versions that changed since.
    pub(super) fn answers(
        &self,
        conflicts: &[Conflict],
    ) -> Option<BTreeMap<String, VersionChoice>> {
        (!conflicts.is_empty()).then(|| self.chosen.clone())
    }
}

/// Keeps `side`'s version of `slug` in the next Sync.
pub(crate) fn choose(s: &mut State, slug: &str, side: Side) {
    let conflicts = s.snapshot.sync.conflicts.clone();
    if let Some(page) = page(s) {
        page.choices.choose(&conflicts, slug, side);
    }
}

#[cfg(test)]
mod tests;
