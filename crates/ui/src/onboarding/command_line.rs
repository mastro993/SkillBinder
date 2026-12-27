//! The Use SkillBinder from your terminal step (spec's command step, ADR 0027): the lead, an
//! example command, where Install puts it, and one status line, then Skip and Install at the
//! right, as the prototype draws them. Installed, it reads "skillbinder is ready" and moves on by
//! itself; on Linux with `~/.local/bin` off the PATH it shows the line to add and waits for
//! Continue.

#[cfg(test)]
mod tests;

use super::offers::{Install, Read, offers, reread_command};
use super::view::{StepView, button, lead, note, primary};
use super::{Held, Place, Until, edit, shown, still};
use crate::copied;
use crate::short_work;
use crate::state::State;
use rune::{El, row, text};
use rune_kit::{ButtonVariant, Kit};
use skillbinder_design::notice::{page_notice, working_notice};
use skillbinder_design::status_glyph::Status;
use skillbinder_design::tokens::{radius, space, text as style};
use skillbinder_proto::{AppResult, CommandLineState, CommandLineStatus};

const LEAD: &str = "Install the skillbinder command to manage your skills from a terminal, a \
                    script, or an agent. You can do this later in Settings.";
const EXAMPLE: &str = "$ skillbinder preset activate Work";
/// What puts `~/.local/bin` on the PATH.
const EXPORT: &str = r#"export PATH="$HOME/.local/bin:$PATH""#;
const LINE: &str = "onboarding-command-line";

/// Where Install puts the command on this platform.
fn installs_to() -> &'static str {
    if cfg!(windows) {
        "Installs to your PATH."
    } else if cfg!(target_os = "linux") {
        "Installs to ~/.local/bin."
    } else {
        "Installs to /usr/local/bin."
    }
}

/// The status line: what Install did, then the command's state.
#[derive(Debug, Eq, PartialEq)]
enum Line {
    /// Nothing to say yet: where Install puts the command.
    Place,
    Working(&'static str),
    Failed(String),
    Ready(&'static str),
    /// Installed in a folder missing from the PATH.
    OffPath,
}

impl Line {
    fn of(install: &Install, state: Option<CommandLineState>) -> Self {
        match (install, state) {
            (Install::Running, _) if cfg!(target_os = "macos") => {
                Self::Working("Enter your password in the macOS prompt.")
            }
            (Install::Running, _) => Self::Working("Installing…"),
            (Install::Failed(reason), _) => Self::Failed(reason.clone()),
            (Install::Idle, Some(CommandLineState::Installed)) if cfg!(windows) => {
                Self::Ready("skillbinder is ready. Open a new terminal to use it.")
            }
            (Install::Idle, Some(CommandLineState::Installed)) => {
                Self::Ready("skillbinder is ready")
            }
            (Install::Idle, Some(CommandLineState::NotOnPath)) => Self::OffPath,
            (Install::Idle, _) => Self::Place,
        }
    }

    fn el(self, k: &Kit) -> El {
        match self {
            Self::Place => note(installs_to(), "onboarding-command-place", k),
            Self::Working(line) => working_notice(LINE, line, k),
            Self::Failed(reason) => page_notice(LINE, Status::Danger, reason, k),
            Self::Ready(line) => page_notice(LINE, Status::Success, line, k),
            Self::OffPath => note("Add ~/.local/bin to your PATH:", LINE, k),
        }
    }
}

/// Install put the command in place, though on Linux perhaps off the PATH.
fn landed(status: &CommandLineStatus) -> bool {
    matches!(
        status.state,
        CommandLineState::Installed | CommandLineState::NotOnPath
    )
}

/// The step at `place`; gone back to once settled, it offers no Skip, and the frame's Continue is
/// the primary.
pub(super) fn view(s: &State, place: &Place, k: &Kit) -> StepView {
    let offers = offers(s);
    let status = offers.and_then(|offers| offers.command.known());
    let state = status.map(|status| status.state);
    let install = offers.map_or(&Install::Idle, |offers| &offers.install);
    let off_path = state == Some(CommandLineState::NotOnPath);
    let export = off_path.then(|| {
        copied::command(
            s,
            "onboarding-command-export",
            EXPORT,
            |_: &mut State| {},
            k,
        )
    });
    let line = Line::of(install, state).el(k);
    StepView {
        title: "Use SkillBinder from your terminal",
        wide: false,
        body: [lead(LEAD, k), example(k), line]
            .into_iter()
            .chain(export)
            .collect(),
        leading: None,
        actions: actions(s, place, state, install, k),
    }
}

/// The example command in muted monospace on the muted fill.
fn example(k: &Kit) -> El {
    let line = text(EXAMPLE)
        .key("onboarding-command-example")
        .font(style::MONO_SM)
        .color(k.c.text_muted)
        .wrap()
        .min_w(0.0);
    row()
        .w_full()
        .px(space::LG)
        .py(space::SM)
        .radius(radius::MD)
        .fill(k.c.hover)
        .child(line)
}

/// Skip, then Install, or Try again after a failure, beside each other as in the prototype;
/// installed off the PATH, Continue while the frame holds the step; installed, nothing.
fn actions(
    s: &State,
    place: &Place,
    state: Option<CommandLineState>,
    install: &Install,
    k: &Kit,
) -> Vec<El> {
    let window = s.window.as_ref();
    let held = window.is_some_and(|window| window.onboarding.held.is_some());
    match state {
        Some(CommandLineState::NotOnPath) if held => {
            let on = |s: &mut State| edit(s, |frame| frame.held = None);
            let (key, submit) = ("onboarding-command-continue", ButtonVariant::Submit);
            return vec![button("Continue", key, submit, false, on, k)];
        }
        Some(CommandLineState::Installed | CommandLineState::NotOnPath) => return Vec::new(),
        _ => {}
    }
    let (settled, still) = (place.settled(), still(s));
    let ghost = ButtonVariant::Ghost;
    let skip =
        (!settled).then(|| button("Skip", "onboarding-skip-command", ghost, still, settle, k));
    let label = match install {
        Install::Failed(_) => "Try again",
        Install::Idle | Install::Running => "Install",
    };
    let install = button(
        label,
        "onboarding-install-command",
        primary(settled),
        still || state.is_none(),
        run_install,
        k,
    );
    skip.into_iter().chain([install]).collect()
}

/// Skip: saves that the step was asked, and moves on.
fn settle(s: &mut State) {
    let client = s.svc.client.clone();
    let settling = async move { client.settle_command_line().await };
    short_work::run(s, settling, |_, _| {});
}

/// Installs the command, holding the frame on the step unless it is settled: once installed an
/// unsettled step no longer applies until it is settled, while a settled one keeps applying and is
/// left by the frame's Continue. A failure shows on the step rather than in the error notice.
fn run_install(s: &mut State) {
    let Some(place) = shown(s) else {
        return;
    };
    let client = s.svc.client.clone();
    let install = async move {
        let status = client.install_command_line().await?;
        if landed(&status) {
            client.settle_command_line().await?;
        }
        Ok(status)
    };
    let started = short_work::run(s, async move { Ok(install.await) }, |s, installed| {
        if let Ok(installed) = installed {
            installed_command(s, installed.clone());
        }
    });
    if started {
        let until = Until::Told;
        edit(s, |frame| {
            frame.offers.install = Install::Running;
            frame.held = (!place.settled()).then_some(Held { place, until });
        });
    }
}

/// Shows what Install did. Installed, the step reads "skillbinder is ready" for a moment, then
/// moves on; off the PATH, it waits for Continue. Cancelling the administrator prompt leaves it as
/// it was.
fn installed_command(s: &mut State, installed: AppResult<CommandLineStatus>) {
    let failed = installed.is_err();
    edit(s, |frame| {
        frame.offers.install = Install::Idle;
        match installed {
            Ok(status) => {
                match status.state {
                    CommandLineState::Installed => {
                        let held = frame.held.take();
                        frame.held = held.map(|held| Held::moment(held.place));
                    }
                    CommandLineState::NotOnPath => {}
                    _ => frame.held = None,
                }
                frame.offers.command = Read::Known(status);
            }
            Err(error) => {
                frame.offers.install = Install::Failed(error.message);
                frame.held = None;
            }
        }
    });
    if failed {
        reread_command(s);
    }
}
