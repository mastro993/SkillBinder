//! One module per page: its state, view, handlers, and the queries only it reads. A page not on
//! this branch yet keeps only the queries other code reads, until it is ported (ADR 0044).

pub(crate) mod agents;
pub(crate) mod explore;
pub(crate) mod import;
pub(crate) mod library;
pub(crate) mod skill;
pub(crate) mod sync;
pub(crate) mod workspace;

use crate::snapshot_query::library_skill;
use skillbinder_proto::{AppSnapshot, SkillId};

/// What the pages keep between frames.
#[derive(Default)]
pub(crate) struct Pages {
    pub(crate) library: library::LibraryPage,
    pub(crate) skill: skill::SkillPage,
    /// The skill whose place popover is open, on whichever page shows its trigger.
    pub(crate) popover: Option<SkillId>,
}

impl Pages {
    /// Follows `snapshot`: a popover whose skill is gone closes.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        let gone = |id: &SkillId| library_skill(snapshot, id).is_none();
        self.popover.take_if(|id| gone(id));
        self.library.follow(snapshot);
    }

    /// The window left its page: what belongs to one page closes.
    pub(crate) fn leave(&mut self) {
        self.popover = None;
        self.library.leave();
        self.skill = skill::SkillPage::default();
    }
}
