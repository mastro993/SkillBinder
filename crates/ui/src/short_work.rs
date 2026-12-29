//! The window's short work: a change that shows no progress strip, such as filing a skill in a
//! folder or removing one from a place, runs on the client's runtime while the gate refuses other
//! work (spec rule 12). A refusal shows in the error notice. [`ask`] runs what the gate leaves
//! alone.

use crate::state::State;
use rune::Tx;
use rune::machine::Attempt;
use skillbinder_proto::{AppError, AppResult};
use std::future::Future;

/// Runs `work` unless anything blocks it, and returns whether it started. Once it returns, the
/// gate takes work again, a refusal shows in the error notice, and `landed` gets its result.
pub(crate) fn run<T: Send + 'static>(
    s: &mut State,
    work: impl Future<Output = AppResult<T>> + Send + 'static,
    landed: impl FnOnce(&mut State, &AppResult<T>) + Send + 'static,
) -> bool {
    if s.gate.blocked(&s.snapshot) {
        return false;
    }
    let attempt = s.attempts.next();
    s.gate.attempt = Some(attempt);
    if let Some(window) = &mut s.window {
        window.error = None;
    }
    ask(s, work, move |s, result, _| {
        finish(s, attempt, result, landed)
    });
    true
}

/// Runs `work` beside whatever the gate holds, for work that waits on the user or another program,
/// such as the administrator prompt, or that only reads or saves a setting. `landed` gets its
/// result on the UI thread, with or without a window.
pub(crate) fn ask<T: Send + 'static>(
    s: &State,
    work: impl Future<Output = AppResult<T>> + Send + 'static,
    landed: impl FnOnce(&mut State, AppResult<T>, &mut Tx) + Send + 'static,
) {
    let app = s.svc.app.clone();
    let runtime = s.svc.client.runtime();
    let handle = runtime.spawn(work);
    runtime.spawn(async move {
        let result = handle.await.unwrap_or_else(|_| Err(AppError::storage()));
        app.update(move |s, tx| landed(s, result, tx));
    });
}

fn finish<T>(
    s: &mut State,
    attempt: Attempt,
    result: AppResult<T>,
    landed: impl FnOnce(&mut State, &AppResult<T>),
) {
    if s.gate.attempt == Some(attempt) {
        s.gate.attempt = None;
    }
    if let (Err(error), Some(window)) = (&result, &mut s.window) {
        window.error = Some(error.clone());
    }
    landed(s, &result);
}
