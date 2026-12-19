//! How the smoke drives the window from its thread: each act runs on the UI thread, in order, and
//! each expectation reads the last presented frame until it holds or the step times out.

use crate::state::State;
use rune::{AppHandle, DiagnosticGuard, DiagnosticSeverity, ElementInfo, Tx};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

/// How long one step waits for what it expects: a cold GPU start on CI is slow.
const STEP_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a step waits before it reads the next frame.
const RETRY: Duration = Duration::from_millis(50);

/// `Ok` when `holds`, otherwise `why`.
pub(super) fn ensure(holds: bool, why: &str) -> Result<(), String> {
    if holds { Ok(()) } else { Err(why.to_owned()) }
}

/// The app the smoke drives, and the Rune diagnostics that fail it.
pub(super) struct Driver {
    app: AppHandle<State>,
    failures: Failures,
}

impl Driver {
    pub(super) fn new(app: AppHandle<State>) -> Self {
        Self {
            app,
            failures: Failures::tap(),
        }
    }

    /// Runs `act` on the UI thread, after everything asked before it.
    pub(super) fn act(&self, act: impl FnOnce(&mut State, &mut Tx) + Send + 'static) {
        self.app.update(act);
    }

    /// What `read` finds in the state.
    pub(super) fn read<T: Send + 'static>(
        &self,
        read: impl FnOnce(&State) -> T + Send + 'static,
    ) -> Result<T, String> {
        let (sent, answer) = mpsc::channel();
        self.app.update_if(move |s, _| {
            let _ = sent.send(read(s));
            false
        });
        answer
            .recv_timeout(STEP_TIMEOUT)
            .map_err(|_| "the window stopped answering".to_owned())
    }

    /// Waits until the state and the presented frame show what `holds` asks, failing as `what`
    /// with the last reason it gave once the step times out, or as soon as Rune reports a failure.
    pub(super) fn expect(
        &self,
        what: &str,
        holds: impl Fn(&State, &Frame<'_>) -> Result<(), String> + Send + Sync + 'static,
    ) -> Result<(), String> {
        let holds = Arc::new(holds);
        let deadline = Instant::now() + STEP_TIMEOUT;
        loop {
            let (sent, answer) = mpsc::channel();
            let check = Arc::clone(&holds);
            self.app.update(move |_, tx| {
                tx.read_elements(move |s: &mut State, elements, _| {
                    let _ = sent.send(check(s, &Frame(elements)));
                });
            });
            let found = answer
                .recv_timeout(STEP_TIMEOUT)
                .map_err(|_| format!("{what}: the window stopped answering"))?;
            self.failures
                .check()
                .map_err(|why| format!("{what}: {why}"))?;
            match found {
                Ok(()) => return Ok(()),
                Err(why) if Instant::now() >= deadline => return Err(format!("{what}: {why}")),
                Err(_) => std::thread::sleep(RETRY),
            }
        }
    }

    /// Quits the app, once Rune has reported nothing that fails the run.
    pub(super) fn quit(&self) {
        self.app.quit();
    }
}

/// The elements of the last presented frame.
pub(super) struct Frame<'a>(&'a [ElementInfo]);

impl Frame<'_> {
    /// Whether the element keyed `key` shows, and is not on its way out.
    pub(super) fn shows(&self, key: &str) -> bool {
        self.keyed(key).next().is_some()
    }

    /// The text the element keyed `key` shows.
    pub(super) fn text_of(&self, key: &str) -> Option<&str> {
        self.keyed(key).find_map(|element| element.text.as_deref())
    }

    /// Whether an element inside the one keyed `key` shows `text`.
    pub(super) fn shows_text_in(&self, key: &str, text: &str) -> bool {
        let shown =
            |element: &&ElementInfo| element.text.as_deref().is_some_and(|t| t.contains(text));
        self.0
            .iter()
            .filter(shown)
            .any(|element| self.inside(element, key))
    }

    /// Whether focus is on the element keyed `key` or inside it.
    pub(super) fn focus_within(&self, key: &str) -> bool {
        let focused = self.0.iter().find(|element| element.focused);
        focused.is_some_and(|element| self.inside(element, key))
    }

    fn keyed<'k>(&self, key: &'k str) -> impl Iterator<Item = &ElementInfo> + use<'_, 'k> {
        let keyed = move |element: &&ElementInfo| element.key.as_deref() == Some(key);
        self.0
            .iter()
            .filter(keyed)
            .filter(|element| !element.exiting)
    }

    /// Whether `element` is the one keyed `key` or inside it: their paths come from one tree.
    fn inside(&self, element: &ElementInfo, key: &str) -> bool {
        let path = element.path.as_str();
        self.keyed(key).any(|outer| {
            let rest = path.strip_prefix(outer.path.as_str());
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }
}

/// Error and fatal Rune diagnostics since the run started (ADR 0048).
struct Failures {
    found: Arc<Mutex<Vec<String>>>,
    _tap: DiagnosticGuard,
}

impl Failures {
    fn tap() -> Self {
        let found = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&found);
        let tap = rune::tap_diagnostics(move |diagnostic| {
            let severity = diagnostic.severity();
            if matches!(
                severity,
                DiagnosticSeverity::Error | DiagnosticSeverity::Fatal
            ) {
                let mut found = sink.lock().unwrap_or_else(PoisonError::into_inner);
                found.push(format!("{}: {}", diagnostic.code(), diagnostic.message()));
            }
        });
        Self { found, _tap: tap }
    }

    fn check(&self) -> Result<(), String> {
        let found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        ensure(
            found.is_empty(),
            &format!("Rune reported {}", found.join("; ")),
        )
    }
}
