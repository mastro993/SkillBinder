//! What the app refuses while work runs (spec rule 12, A7): a blocking change until it returns,
//! the window's short work, and the command's own short changes. It lives outside the window, so
//! a command, and the menu bar menu once it lands (#323), refuse the same.

use crate::activity::Activity;
use crate::state::State;
use skillbinder_proto::{AppError, AppResult, AppSnapshot};
use std::future::Future;

/// The work that blocks a new change.
#[derive(Clone, Debug, Default)]
pub(crate) struct Gate {
    /// The blocking change, until it returns.
    pub(crate) change: Option<Activity>,
    /// The window's short work: a dialog's operation.
    pub(crate) busy: bool,
    /// The `skillbinder` command's own short changes that run now, which the window refuses
    /// others during as it does during its own.
    pub(crate) commands: usize,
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

    /// Counts a command's short change as running, or as done.
    pub(crate) fn command_change(&mut self, running: bool) {
        self.commands = if running {
            self.commands + 1
        } else {
            self.commands.saturating_sub(1)
        };
    }

    /// The window closed: its short work no longer blocks. A change still running stays until it
    /// returns.
    pub(crate) fn window_closed(&mut self) {
        self.busy = false;
    }
}

/// Runs `operation`, a blocking change, on the client's runtime, refusing new changes until it
/// returns; then `returned` gets its result on the UI thread, once the gate takes changes again.
/// Refused, with `operation` dropped and `returned` never called, while anything blocks a change.
pub(crate) fn block<F>(
    s: &mut State,
    activity: Activity,
    operation: F,
    returned: impl FnOnce(&mut State, AppResult<()>) + Send + 'static,
) where
    F: Future<Output = AppResult<()>> + Send + 'static,
{
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    s.gate.change = Some(activity);
    let app = s.svc.app.clone();
    let runtime = s.svc.client.runtime();
    let handle = runtime.spawn(operation);
    runtime.spawn(async move {
        let result = handle.await.unwrap_or_else(|_| Err(AppError::storage()));
        app.update(move |s, _| {
            s.gate.change = None;
            returned(s, result);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::Gate;
    use crate::activity::Activity;
    use crate::snapshot_query::fixture::Fixture;

    fn switching() -> Option<Activity> {
        Some(Activity::Switching {
            preset: "Review".into(),
        })
    }

    #[test]
    fn short_work_a_change_or_update_all_blocks() {
        let mut snapshot = Fixture::new().build();
        assert!(!Gate::default().blocked(&snapshot));
        let busy = Gate {
            busy: true,
            ..Gate::default()
        };
        assert!(busy.blocked(&snapshot));
        let running = Gate {
            change: switching(),
            ..Gate::default()
        };
        assert!(running.blocked(&snapshot));
        let mut command = Gate::default();
        command.command_change(true);
        assert!(command.blocked(&snapshot));
        command.command_change(false);
        assert!(!command.blocked(&snapshot));
        snapshot.updating = Some((0, 2));
        assert!(Gate::default().blocked(&snapshot));
    }

    #[test]
    fn a_git_operation_refuses_update_all_but_not_a_change() {
        let mut snapshot = Fixture::new().build();
        assert!(!Gate::default().refuses_update_all(&snapshot));
        snapshot.syncing = Some(skillbinder_proto::SyncAction::Push);
        assert!(Gate::default().refuses_update_all(&snapshot));
        assert!(!Gate::default().blocked(&snapshot));
    }

    #[test]
    fn closing_the_window_keeps_only_a_running_change() {
        let mut gate = Gate {
            change: switching(),
            busy: true,
            ..Gate::default()
        };
        gate.window_closed();
        assert!(!gate.busy);
        assert!(gate.change.is_some());
    }
}
