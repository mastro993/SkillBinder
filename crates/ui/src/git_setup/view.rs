//! The Git install flow's pieces: the status line, the command box with Copy, and the Install Git
//! and Download Git buttons.

use super::flow::{act, copied};
use super::{Action, GitButton, GitFacts, Status, Waiting};
use crate::copied::command;
use crate::state::State;
use rune::{El, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Spinner};
use skillbinder_design::notice::{page_notice, quiet_notice, working_notice};
use skillbinder_design::status_glyph::Status as Tone;
use skillbinder_design::tokens::icon as glyph;

/// The one status line keyed `key`, if any: Kit's spinner while waiting, check-circle once Git is
/// found, and alert-circle when winget failed or Git is too old.
pub(crate) fn status_line(s: &State, key: &str, k: &Kit) -> Option<El> {
    let waiting = s.window.as_ref().and_then(|window| window.git.waiting);
    let status = GitFacts::of(&s.snapshot.bootstrap).status(waiting)?;
    let line = status.text();
    Some(match status {
        Status::Waiting(_) => working_notice(key, line, k),
        Status::Ready(_) => page_notice(key, Tone::Success, line, k),
        Status::Failed => page_notice(key, Tone::Danger, line, k),
        Status::TooOld(_) => quiet_notice(key, line, k),
    })
}

/// The package manager's command on the muted surface, with Copy, which starts the wait.
pub(crate) fn command_box(s: &State, install: &str, k: &Kit) -> El {
    command(s, "git-command", install, copied, k)
}

/// The `button`, the primary if `primary`, which does nothing while `inactive`.
pub(crate) fn button(button: GitButton, primary: bool, inactive: bool, k: &Kit) -> El {
    let (key, label) = match button {
        GitButton::Install => ("git-install", "Install Git"),
        GitButton::Download => ("git-download", "Download Git"),
    };
    let variant = match primary {
        true => ButtonVariant::Submit,
        false => ButtonVariant::Neutral,
    };
    Button::new(label)
        .variant(variant)
        .aria_disabled(inactive)
        .on_press(move |s: &mut State, tx: &mut Tx| act(s, button.action(), tx))
        .build(k)
        .key(key)
}

/// The small button, keyed `key`, that ends a page's quiet "needs Git" line: Install Git, reading
/// "Installing Git" while the installer runs, or Download Git where nothing installs it.
pub(crate) fn line_button(s: &State, key: &str, k: &Kit) -> El {
    let waiting = s.window.as_ref().and_then(|window| window.git.waiting);
    let install = GitFacts::of(&s.snapshot.bootstrap).actions().install;
    let installing = install && waiting == Some(Waiting::Installer);
    let (action, label) = match (install, installing) {
        (true, true) => (Action::Install, "Installing Git"),
        (true, false) => (Action::Install, "Install Git"),
        (false, _) => (Action::Download, "Download Git"),
    };
    let mut button = Button::new(label)
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .aria_disabled(installing || s.gate.blocked(&s.snapshot))
        .on_press(move |s: &mut State, tx: &mut Tx| act(s, action, tx));
    if installing {
        button = button.leading(Spinner::new().size(glyph::SM).build(k));
    }
    button.build(k).key(key)
}
