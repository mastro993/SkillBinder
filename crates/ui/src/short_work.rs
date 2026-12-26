//! The window's short work: a change that shows no progress strip, such as filing a skill in a
//! folder or removing one from a place, runs on the client's runtime while the gate refuses other
//! work (spec rule 12). A refusal shows in the error notice.

use crate::state::State;
use rune::machine::Attempt;
use skillbinder_proto::AppResult;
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
    let app = s.svc.app.clone();
    s.svc.client.runtime().spawn(async move {
        let result = work.await;
        app.update(move |s, _| finish(s, attempt, result, landed));
    });
    true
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
