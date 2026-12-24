//! What the app refuses while work runs (spec rule 12, A7): a blocking change until it returns
//! and, in a window, until its strip ends, the window's short work, and the command's own short
//! changes. It lives outside the window, so
//! a command and the menu bar menu refuse the same.

use crate::activity::Activity;
use rune::machine::Attempt;
use skillbinder_proto::AppSnapshot;

/// The blocking change the gate holds for (ADR 0007).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Change {
    /// It runs.
    Running(Activity),
    /// It returned, and the window's strip is still up: it is about to end, or it shows the
    /// Done pill.
    Showing,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Gate {
    /// The blocking change, from its start until it returns or, in a window, until the strip
    /// ends.
    pub(crate) change: Option<Change>,
    /// The window's short work: the dialog operation still running. It outlives the window, which
    /// can hide while it runs, until its landing clears it.
    pub(crate) attempt: Option<Attempt>,
    /// The `skillbinder` command's own short changes that run now.
    pub(crate) commands: usize,
}

impl Gate {
    pub(crate) fn blocked(&self, snapshot: &AppSnapshot) -> bool {
        self.change.is_some() || self.blocked_besides_strip(snapshot)
    }

    /// Whether anything blocks but a strip that shows a returned change: a command's answers to
    /// the copies its own change left wait only on work started since.
    pub(crate) fn blocked_besides_strip(&self, snapshot: &AppSnapshot) -> bool {
        self.attempt.is_some()
            || self.commands > 0
            || self.running().is_some()
            || snapshot.updating.is_some()
    }

    /// Whether it refuses what a running Sync refuses too: Update all, and ignoring a found skill.
    pub(crate) fn blocked_or_syncing(&self, snapshot: &AppSnapshot) -> bool {
        self.blocked(snapshot) || snapshot.syncing.is_some()
    }

    pub(crate) fn command_change(&mut self, running: bool) {
        self.commands = if running {
            self.commands + 1
        } else {
            self.commands.saturating_sub(1)
        };
    }

    /// The blocking change that runs now, if one does.
    pub(crate) fn running(&self) -> Option<&Activity> {
        match &self.change {
            Some(Change::Running(activity)) => Some(activity),
            Some(Change::Showing) | None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, Gate};
    use crate::activity::Activity;
    use crate::snapshot_query::fixture::Fixture;
    use rune::machine::Seq;

    fn switching() -> Option<Change> {
        Some(Change::Running(Activity::Switching {
            preset: "Review".into(),
        }))
    }

    #[test]
    fn short_work_a_change_or_update_all_blocks() {
        let mut snapshot = Fixture::new().build();
        assert!(!Gate::default().blocked(&snapshot));
        let busy = Gate {
            attempt: Some(Seq::new().next()),
            ..Gate::default()
        };
        assert!(busy.blocked(&snapshot));
        let running = Gate {
            change: switching(),
            ..Gate::default()
        };
        assert!(running.blocked(&snapshot));
        assert!(running.running().is_some());
        // The strip of a change that returned still blocks, but nothing runs.
        let showing = Gate {
            change: Some(Change::Showing),
            ..Gate::default()
        };
        assert!(showing.blocked(&snapshot));
        assert_eq!(showing.running(), None);
        let mut command = Gate::default();
        command.command_change(true);
        assert!(command.blocked(&snapshot));
        command.command_change(false);
        assert!(!command.blocked(&snapshot));
        snapshot.updating = Some((0, 2));
        assert!(Gate::default().blocked(&snapshot));
    }

    #[test]
    fn a_git_operation_blocked_or_syncing_but_not_a_change() {
        let mut snapshot = Fixture::new().build();
        assert!(!Gate::default().blocked_or_syncing(&snapshot));
        snapshot.syncing = Some(skillbinder_proto::SyncAction::Push);
        assert!(Gate::default().blocked_or_syncing(&snapshot));
        assert!(!Gate::default().blocked(&snapshot));
    }
}
