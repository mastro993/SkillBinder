//! A newer SkillBinder this copy can install or offer (app updates spec): what keeps Restart
//! waiting, Restart itself, and why an update is only offered for download. Settings, the app
//! update notice, and the menu bar menu share it, so all three wait for the same work.

use crate::state::{Gate, State};
use rune::El;
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_proto::{AppResult, AppSnapshot, CannotInstall, InstallState, SyncAction};

/// What keeps Restart unavailable until it finishes (rule 10).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RestartBlocker {
    Sync,
    Push,
    UpdateAll,
    Install,
    Change,
}

impl RestartBlocker {
    /// What keeps Restart unavailable while `gate` holds, wherever the work started.
    pub(crate) fn of(snapshot: &AppSnapshot, gate: &Gate) -> Option<Self> {
        let explore = &snapshot.explore;
        let mut installs = explore.installs.values();
        let installing = !explore.install_all.is_empty()
            || installs.any(|install| *install == InstallState::Installing);
        match snapshot.syncing {
            Some(SyncAction::Push) => Some(Self::Push),
            Some(_) => Some(Self::Sync),
            None if snapshot.updating.is_some() => Some(Self::UpdateAll),
            None if installing => Some(Self::Install),
            None if gate.blocked(snapshot) || snapshot.activation.is_some() => Some(Self::Change),
            None => None,
        }
    }

    fn tooltip(self) -> &'static str {
        match self {
            Self::Sync => "Available when Sync finishes",
            Self::Push => "Available when Push finishes",
            Self::UpdateAll => "Available when Update all finishes",
            Self::Install => "Available when installing finishes",
            Self::Change => "Available when the change finishes",
        }
    }
}

/// Why a download-only update is not installed in place (rule 13).
pub(crate) fn reason_line(reason: CannotInstall) -> &'static str {
    match reason {
        CannotInstall::OutsideApplications => {
            "Move SkillBinder to Applications to update automatically."
        }
        CannotInstall::NotWritable => "SkillBinder can't write to its folder.",
        CannotInstall::NotInstalled if cfg!(windows) => {
            "This copy wasn't installed by the SkillBinder installer."
        }
        CannotInstall::NotInstalled => "Download it from the release page.",
    }
}

/// The primary Restart keyed `key`: while long work runs it is unavailable, and its tooltip says
/// until when.
pub(crate) fn restart_button(s: &State, key: &str, k: &Kit) -> El {
    let blocker = RestartBlocker::of(&s.snapshot, &s.gate);
    let button = Button::new("Restart")
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::Small)
        .aria_disabled(blocker.is_some())
        .on_press(restart);
    match blocker {
        Some(blocker) => button.help(blocker.tooltip()),
        None => button,
    }
    .build(k)
    .key(key)
}

/// Quits so the ready app update installs and the app opens again, unless a blocker runs.
pub(crate) fn restart(s: &mut State) {
    if RestartBlocker::of(&s.snapshot, &s.gate).is_none() {
        let asked = s.svc.client.request_restart();
        requested(s, asked);
    }
}

/// The engine took the request, so the app quits, or refused it, which the window's error notice
/// says; Restart in the menu bar menu opens the window for it.
fn requested(s: &mut State, asked: AppResult<()>) {
    match asked {
        Ok(()) => s.svc.app.quit(),
        Err(error) => {
            s.open_window();
            s.show_error(error);
        }
    }
}

#[cfg(test)]
mod tests;
