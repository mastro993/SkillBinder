//! What the window refuses while work runs, which outlives the window so the menu bar menu
//! refuses the same (spec rule 12, A7): the blocking change, from its start until its strip ends,
//! and the window's short work.

mod window;

pub use window::main_window_closed;
pub(crate) use window::{block, command_change, main_view, opened, start_change, update_main_view};

use crate::native_view::{Activity, Landing};
use skillbinder_proto::{AppError, AppSnapshot};

/// The work that blocks a new change, in the window and in the menu.
#[derive(Clone, Debug, Default)]
pub(crate) struct Gate {
    /// The blocking change, from its start until its strip ends, or until it returns when no
    /// window shows its strip.
    pub(crate) change: Option<Change>,
    /// The window's short work: a single Update or an optimistic save.
    pub(crate) busy: bool,
    /// The `skillbinder` command's own short changes that run now, which the window refuses
    /// others during as it does during its saves.
    pub(crate) commands: usize,
}

/// A blocking change and how far it has got.
#[derive(Clone, Debug)]
pub(crate) struct Change {
    pub(crate) activity: Activity,
    pub(crate) state: ChangeState,
}

#[derive(Clone, Debug)]
pub(crate) enum ChangeState {
    Running,
    /// It returned; the window's strip ends from here.
    Landed(Landing),
    /// The engine refused it; the window's strip closes from here and shows the error.
    Refused(AppError),
}

impl Gate {
    /// Whether a new change is refused, which an Update all in `snapshot` also does, however
    /// it started.
    pub(crate) fn blocked(&self, snapshot: &AppSnapshot) -> bool {
        self.busy || self.commands > 0 || self.change.is_some() || snapshot.updating.is_some()
    }

    /// Whether Update all is refused: as a change is, and while a Git operation runs.
    pub(crate) fn refuses_update_all(&self, snapshot: &AppSnapshot) -> bool {
        self.blocked(snapshot) || snapshot.syncing.is_some()
    }

    /// The change while it runs.
    pub(crate) fn running(&self) -> Option<&Activity> {
        self.change
            .as_ref()
            .filter(|change| matches!(change.state, ChangeState::Running))
            .map(|change| &change.activity)
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, ChangeState, Gate};
    use crate::native_view::fixture::Fixture;
    use crate::native_view::{Activity, Landing};

    /// A gate with `state`'s change, switching to Review, and the window's short work when `busy`.
    pub(super) fn gate(state: Option<ChangeState>, busy: bool) -> Gate {
        Gate {
            change: state.map(|state| Change {
                activity: Activity::Switching {
                    preset: "Review".into(),
                },
                state,
            }),
            busy,
            ..Gate::default()
        }
    }

    #[test]
    fn short_work_any_change_or_update_all_blocks() {
        let mut snapshot = Fixture::new().build();
        assert!(!gate(None, false).blocked(&snapshot));
        assert!(gate(None, true).blocked(&snapshot));
        for state in [
            ChangeState::Running,
            ChangeState::Landed(Landing::default()),
            ChangeState::Refused(skillbinder_proto::AppError::storage()),
        ] {
            assert!(gate(Some(state), false).blocked(&snapshot));
        }
        snapshot.updating = Some((0, 2));
        assert!(gate(None, false).blocked(&snapshot));
    }

    #[test]
    fn a_git_operation_refuses_update_all_but_not_a_change() {
        let mut snapshot = Fixture::new().build();
        assert!(!gate(None, false).refuses_update_all(&snapshot));
        assert!(gate(None, true).refuses_update_all(&snapshot));
        snapshot.syncing = Some(skillbinder_proto::SyncAction::Push);
        assert!(gate(None, false).refuses_update_all(&snapshot));
        assert!(!gate(None, false).blocked(&snapshot));
    }

    #[test]
    fn only_a_running_change_runs() {
        assert!(gate(Some(ChangeState::Running), false).running().is_some());
        let landed = gate(Some(ChangeState::Landed(Landing::default())), false);
        assert!(landed.running().is_none());
    }
}
