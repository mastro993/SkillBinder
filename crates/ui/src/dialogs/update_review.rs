//! The "Update <slug>" review (ADR 0037, R1 to R13): Update on one skill, from its page's header
//! or its row's menu, opens it. It fetches the source and shows the changes from the skill's
//! library content to the fetched content, and nothing is written until its Update is pressed.
//! Update lands only the version shown; when the source or the library content moved since, the
//! dialog shows the changes now and asks again. A fetch that failed can be retried; content an
//! update would refuse says why, without Retry.

#[cfg(test)]
mod tests;
mod view;

pub(super) use view::view;

use super::DialogState;
use crate::skill_updates::{fetch_failed, show_outcome};
use crate::state::State;
use rune::Tx;
use rune::machine::Attempt;
use rune_kit::diff::{DiffState, PreparedDiff};
use skillbinder_client::Client;
use skillbinder_design::diff_view::{KeepsDiff, changed_files};
use skillbinder_proto::{
    Moved, ReviewedOutcome, ReviewedUpdate, SkillId, UpdateOutcome, UpdateReview as Review,
};

/// The open review.
pub(crate) struct UpdateReview {
    id: SkillId,
    /// The control that opened it, which takes the focus back once it closes.
    opener: String,
    phase: Phase,
}

/// What the dialog shows.
enum Phase {
    /// This fetch of the source runs (R7).
    Fetching(Attempt),
    /// The changes, whose lines the window's diff holds (R1 to R5).
    Ready {
        review: Box<Review>,
        /// Why these changes replaced the reviewed ones (R9).
        moved: Option<Moved>,
        /// The Update that runs, which only its landing ends (R11).
        updating: Option<Attempt>,
    },
    Failed(Failure),
}

/// Why the changes, or their update, failed (R10).
struct Failure {
    message: String,
    /// Whether fetching again can help, as it can after a fetch failure but not a refusal.
    retry: bool,
}

/// Changes ready to show, their patch read off the UI thread.
struct Changes {
    review: Box<Review>,
    diff: PreparedDiff,
    moved: Option<Moved>,
}

impl UpdateReview {
    /// Whether its Update runs.
    pub(super) fn updating(&self) -> bool {
        matches!(
            self.phase,
            Phase::Ready {
                updating: Some(_),
                ..
            }
        )
    }

    /// Shows the changes, or why there are none, in place of what it showed.
    fn show(&mut self, diff: &mut DiffState, changes: Result<Changes, Failure>) {
        self.phase = match changes {
            Ok(changes) => {
                // The kit redraws a line only when its state counts a new set of files.
                let _ = diff.adopt_prepared(changes.diff);
                Phase::Ready {
                    review: changes.review,
                    moved: changes.moved,
                    updating: None,
                }
            }
            Err(failure) => Phase::Failed(failure),
        };
    }
}

impl KeepsDiff for State {
    fn diff(&self) -> &DiffState {
        &self.diff
    }

    fn diff_mut(&mut self) -> &mut DiffState {
        &mut self.diff
    }

    /// Why the open review shows the file without its lines (R5).
    fn file_note(&self, file: usize) -> Option<String> {
        match &self.window.as_ref()?.dialog {
            DialogState::UpdateReview(UpdateReview {
                phase: Phase::Ready { review, .. },
                ..
            }) => review.files.get(file)?.shown.note(),
            _ => None,
        }
    }
}

/// Opens skill `id`'s review from the control keyed `opener`, and fetches its source.
pub(crate) fn open(s: &mut State, id: SkillId, opener: String) {
    let phase = Phase::Fetching(fetch(s, id.clone()));
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::UpdateReview(UpdateReview { id, opener, phase });
    }
}

/// Fetches the source again after a failure.
fn retry(s: &mut State) {
    let Some(id) = open_in(s).map(|(dialog, _)| dialog.id.clone()) else {
        return;
    };
    let attempt = fetch(s, id);
    if let Some((dialog, _)) = open_in(s) {
        dialog.phase = Phase::Fetching(attempt);
    }
}

/// The open review and the window's diff.
fn open_in(s: &mut State) -> Option<(&mut UpdateReview, &mut DiffState)> {
    match &mut s.window.as_mut()?.dialog {
        DialogState::UpdateReview(dialog) => Some((dialog, &mut s.diff)),
        _ => None,
    }
}

fn fetch(s: &mut State, id: SkillId) -> Attempt {
    let attempt = s.attempts.next();
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let changes = match client.review_update(id.clone()).await {
            Ok(review) => changes(review, None),
            Err(error) => Err(Failure {
                message: fetch_failed(&id, &error.message),
                retry: error.retryable,
            }),
        };
        app.update(move |s, tx| fetched(s, attempt, changes, tx));
    });
    attempt
}

/// `review` with its patch read, unless the patch does not hold the files the review lists: a
/// file's note, and what Update lands, would then not be what the lines show.
fn changes(review: Review, moved: Option<Moved>) -> Result<Changes, Failure> {
    let diff = changed_files(&review.patch);
    let shown = diff.files().iter().map(|file| file.path());
    if !shown.eq(review.files.iter().map(|file| file.path.as_str())) {
        return Err(Failure {
            message: "These changes could not be shown.".to_owned(),
            retry: false,
        });
    }
    Ok(Changes {
        review: Box::new(review),
        diff,
        moved,
    })
}

/// Shows what fetch `attempt` brought, if the dialog still waits for it.
fn fetched(s: &mut State, attempt: Attempt, changes: Result<Changes, Failure>, tx: &mut Tx) {
    if let Some((dialog, diff)) = open_in(s)
        && matches!(dialog.phase, Phase::Fetching(waiting) if waiting == attempt)
    {
        dialog.show(diff, changes);
        tx.animated();
    }
}

/// What Update came back with.
enum Landing {
    /// It landed, or failed as every update does, its state recording why.
    Updated(UpdateOutcome),
    /// Nothing landed: the changes now, or why Update was refused.
    Shows(Box<Result<Changes, Failure>>),
}

/// Updates the skill to the version shown, as the window's short work, unless other work or a Git
/// operation runs.
fn update(s: &mut State) {
    if s.gate.blocked_or_syncing(&s.snapshot) {
        return;
    }
    let attempt = s.attempts.next();
    let Some((dialog, _)) = open_in(s) else {
        return;
    };
    let Phase::Ready {
        review, updating, ..
    } = &mut dialog.phase
    else {
        return;
    };
    *updating = Some(attempt);
    let reviewed = ReviewedUpdate::from(review.as_ref());
    s.gate.attempt = Some(attempt);
    if let Some(window) = &mut s.window {
        window.error = None;
    }
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let landing = land(&client, reviewed).await;
        app.update(move |s, tx| landed(s, attempt, landing, tx));
    });
}

async fn land(client: &Client, reviewed: ReviewedUpdate) -> Landing {
    match client.update_reviewed(reviewed).await {
        Ok(ReviewedOutcome::Updated(outcome)) => Landing::Updated(outcome),
        Ok(ReviewedOutcome::Moved { moved, review }) => {
            Landing::Shows(Box::new(changes(*review, Some(moved))))
        }
        Err(error) => Landing::Shows(Box::new(Err(Failure {
            message: error.message,
            retry: false,
        }))),
    }
}

/// Update returned: an outcome closes the dialog and shows on the page; anything else shows in
/// the dialog.
fn landed(s: &mut State, attempt: Attempt, landing: Landing, tx: &mut Tx) {
    if s.gate.attempt == Some(attempt) {
        s.gate.attempt = None;
    }
    let Some((dialog, diff)) = open_in(s) else {
        return;
    };
    if !matches!(dialog.phase, Phase::Ready { updating, .. } if updating == Some(attempt)) {
        return;
    }
    match landing {
        Landing::Updated(outcome) => {
            super::close(s);
            show_outcome(s, outcome);
        }
        Landing::Shows(changes) => dialog.show(diff, *changes),
    }
    tx.animated();
}
