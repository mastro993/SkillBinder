//! The step shown while no usable Git is found (design T1 to T7, P2): the lead and one status
//! line, the package manager's command with Copy on Linux, then Skip at the left and Download Git
//! and Install Git at the right. Once Git is found it reads "Git <version> is ready" and moves on
//! by itself.

use super::view::{StepView, button, lead};
use super::{Place, still};
use crate::git_setup::{self, GitButton, GitFacts};
use crate::short_work;
use crate::state::State;
use rune_kit::{ButtonVariant, Kit};

const LEAD: &str = "Git syncs your library between computers and updates skills from their \
                    sources. Everything else works without it, and you can install it later in \
                    Settings.";

/// The step at `place`; once skipped and gone back to, it no longer offers Skip, and Continue is
/// the primary.
pub(super) fn view(s: &State, place: &Place, k: &Kit) -> StepView {
    let facts = GitFacts::of(&s.snapshot.bootstrap);
    let offered = facts.actions();
    let (skipped, still) = (place.settled(), still(s));
    let body = [lead(LEAD, k)]
        .into_iter()
        .chain(git_setup::status_line(s, "onboarding-git-line", k))
        .chain(
            offered
                .command
                .map(|command| git_setup::command_box(s, command, k)),
        );
    let install = offered
        .install
        .then(|| git_setup::button(GitButton::Install, !skipped, still, k));
    let download = !skipped && offered.download_primary;
    let download = git_setup::button(GitButton::Download, download, still, k);
    let ghost = ButtonVariant::Ghost;
    StepView {
        title: facts.title(),
        wide: false,
        body: body.collect(),
        leading: (!skipped).then(|| button("Skip", "onboarding-skip-git", ghost, still, skip, k)),
        actions: [download].into_iter().chain(install).collect(),
    }
}

/// Goes on without Git, which nothing then waits on.
fn skip(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.git.stop_waiting();
    }
    let client = s.svc.client.clone();
    short_work::run(s, async move { client.skip_git().await }, |_, _| {});
}
