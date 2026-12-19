//! The command's way into the state from the client's runtime (ADR 0043): a closure runs on the
//! UI thread, in call order, with or without a window, and its answer comes back.

use super::State;
use rune::AppHandle;
use skillbinder_proto::command_line::{CommandError, ErrorCode};
use tokio::sync::oneshot;

/// A handle on the state for async work.
#[derive(Clone)]
pub(crate) struct Ui(AppHandle<State>);

/// The app quit before the closure ran.
#[derive(Debug)]
pub(crate) struct Quitting;

impl From<Quitting> for CommandError {
    fn from(_: Quitting) -> Self {
        CommandError::new(ErrorCode::Unavailable, "SkillBinder is quitting.")
    }
}

impl Ui {
    pub(crate) fn new(app: AppHandle<State>) -> Self {
        Self(app)
    }

    /// Runs `f` on the state later, in call order, without waiting; dropped once the app quit.
    pub(crate) fn send(&self, f: impl FnOnce(&mut State) + Send + 'static) {
        self.0.update(move |s, _| f(s));
    }

    /// Runs `f` on the state and returns what it returns.
    pub(crate) async fn update<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut State) -> T + Send + 'static,
    ) -> Result<T, Quitting> {
        let (answer, answered) = oneshot::channel();
        self.0.update(move |s, _| {
            let _ = answer.send(f(s));
        });
        answered.await.map_err(|_| Quitting)
    }
}
