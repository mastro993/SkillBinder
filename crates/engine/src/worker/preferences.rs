//! Saving the machine-local preferences.

use super::{Action, Engine};
use skillbinder_proto::{AppError, AppResult, Preferences};
use std::future::Future;

impl Engine {
    /// Saves validated machine-local appearance preferences. The save is queued once this
    /// returns, so saves asked for in turn land in that order, whenever their futures run. It
    /// never waits, so a UI thread can call it.
    pub fn save_preferences(
        &self,
        mut preferences: Preferences,
    ) -> impl Future<Output = AppResult<()>> + Send + use<> {
        self.queued_action(Action::SavePreferences, move |state| {
            if !preferences.sidebar_width.is_finite() {
                return Err(AppError::validation("Sidebar width must be finite."));
            }
            preferences.sidebar_width = preferences.sidebar_width.clamp(192.0, 400.0);
            state.set_setting("preferences", &preferences)
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{lifecycle::EngineConfig, logging::Logger, worker::Engine};
    use skillbinder_proto::{ErrorCategory, Preferences};
    use std::{fs, sync::mpsc};

    #[tokio::test]
    #[expect(
        clippy::unwrap_used,
        reason = "Fixture failures must abort the regression test."
    )]
    async fn saves_queue_in_order_and_log_from_the_worker() {
        let temp = tempfile::tempdir().unwrap();
        let config = EngineConfig::isolated(temp.path().join("data"), temp.path().join("home"));
        let log = Logger::open_session(&config).unwrap();
        let engine = Engine::open(config, log.clone()).unwrap();
        let (release, released) = mpsc::channel::<()>();
        let held = engine.queue(move |_| {
            let _ = released.recv();
            Ok(())
        });
        let save = |sidebar_width| {
            engine.save_preferences(Preferences {
                sidebar_width,
                ..Preferences::default()
            })
        };
        let (first, last) = (save(300.0), save(320.0));
        let written = |line: &str| {
            log.flush();
            let file = temp.path().join("data/logs/skillbinder.log");
            let text = fs::read_to_string(file).unwrap();
            text.matches(line).count()
        };
        let (started, finished) = ("preferences save started", "preferences save finished");
        assert_eq!(written(started), 0, "the caller writes no line");
        release.send(()).unwrap();
        held.await.unwrap();
        // The futures never run, as when a quit drops them, yet both saves land in order and
        // their outcomes are in the log.
        let stored = engine.snapshot().await.unwrap().preferences;
        assert_eq!(stored.sidebar_width, 320.0);
        let refused = save(f32::NAN);
        engine.shutdown().await.unwrap();
        drop((first, last, refused));
        assert_eq!((written(started), written(finished)), (3, 2));
        assert_eq!(written("preferences save failed"), 1);
        // One asked for after the quit never runs, and its future says so.
        let late = save(330.0).await;
        assert!(matches!(late, Err(error) if error.category == ErrorCategory::Cancelled));
    }
}
