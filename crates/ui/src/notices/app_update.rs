//! The app update notice (app updates spec rules 9 to 11, 13, 14): a ready update reads
//! "SkillBinder <v> is ready" with Dismiss and the primary Restart, which waits while long work
//! runs; a download-only one reads "SkillBinder <v> is available" with the reason and the primary
//! Download, which opens the release page. Dismiss, Download, or closing it hides it until the
//! next launch. The first launch of a newer version shows the "Updated to" toast once.

#[cfg(test)]
mod tests;

use super::{Card, Closes, Notice, button, ready};
use crate::app_update::{reason_line, restart_button};
use crate::state::{State, WindowState};
use crate::toasts;
use rune::{El, Tx};
use rune_kit::{ButtonVariant, Kit};
use skillbinder_proto::{AppUpdateState, AppVersion, CannotInstall};

/// The line under a ready update's title.
const READY_LINE: &str = "Restart now, or it installs when you quit.";

/// What the notice offers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Offer {
    Ready(AppVersion),
    DownloadOnly {
        version: AppVersion,
        notes_url: String,
        reason: CannotInstall,
    },
}

/// What the window's notice offers, unless it was dismissed.
pub(super) fn offer(s: &State, window: &WindowState) -> Option<Offer> {
    if !ready(s, window) || s.said.app_update_dismissed {
        return None;
    }
    match &s.snapshot.app_update.state {
        AppUpdateState::Ready { version, .. } => Some(Offer::Ready(*version)),
        AppUpdateState::DownloadOnly {
            version,
            notes_url,
            reason,
        } => Some(Offer::DownloadOnly {
            version: *version,
            notes_url: notes_url.clone(),
            reason: *reason,
        }),
        AppUpdateState::Off
        | AppUpdateState::Idle { .. }
        | AppUpdateState::Checking
        | AppUpdateState::Downloading { .. } => None,
    }
}

pub(super) fn view(s: &State, window: &WindowState, k: &Kit) -> Option<El> {
    let (title, line, primary) = match offer(s, window)? {
        Offer::Ready(version) => (
            format!("SkillBinder {version} is ready"),
            READY_LINE,
            restart_button(s, "app-update-notice-restart", k),
        ),
        Offer::DownloadOnly {
            version,
            notes_url,
            reason,
        } => {
            let download = move |s: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&notes_url);
                dismiss(s);
            };
            let key = "app-update-notice-download";
            (
                format!("SkillBinder {version} is available"),
                reason_line(reason),
                button("Download", key, ButtonVariant::Submit, download, k),
            )
        }
    };
    let dismissed = |s: &mut State, _: &mut Tx| dismiss(s);
    let key = "app-update-notice-dismiss";
    let secondary = button("Dismiss", key, ButtonVariant::Neutral, dismissed, k);
    let card = Card {
        notice: Notice::AppUpdate,
        key: "app-update-notice",
        media: None,
        title,
        line,
        buttons: [secondary, primary],
        closes: Closes::WhileHovered,
    };
    Some(card.build(window, dismiss, k))
}

/// Hides the notice until the next launch, in this window and any opened again.
fn dismiss(s: &mut State) {
    s.said.app_update_dismissed = true;
}

/// The first launch of a newer version says so once, after onboarding (rule 14).
pub(super) fn announce(s: &mut State) {
    let update = &s.snapshot.app_update;
    let (Some(notes), Some(window)) = (&update.updated, &mut s.window) else {
        return;
    };
    if s.snapshot.bootstrap.onboarding.finished && !std::mem::replace(&mut s.said.updated, true) {
        let message = format!("Updated to SkillBinder {}", update.current);
        toasts::offer_release_notes(window, message, notes.clone());
    }
}
