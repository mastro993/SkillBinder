use crate::state::State;
use rune::{AppHandle, DiagnosticGuard, DiagnosticSeverity, ElementInfo, Key, KeyEvent, Mods, Tx};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

/// How long one step waits for what it expects: a cold GPU start on CI is slow.
const STEP_TIMEOUT: Duration = Duration::from_secs(30);
const RETRY_DELAY: Duration = Duration::from_millis(50);
/// How long a refusal must hold: many frames, so the input it refuses has been handled.
const HOLD: Duration = Duration::from_millis(500);

pub(super) fn ensure(holds: bool, why: &str) -> Result<(), String> {
    if holds { Ok(()) } else { Err(why.to_owned()) }
}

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

    /// Presses `key`, with no modifier, where the focus is. It lands a frame later, so wait for
    /// what it does before moving the focus.
    pub(super) fn key(&self, key: Key) {
        let mods = Mods::NONE;
        self.act(move |_, tx| tx.send_key(KeyEvent { key, mods }));
    }

    /// Moves the focus to the element keyed `key`, or the first control inside it, and waits
    /// until it is there.
    pub(super) fn focus(&self, key: &str) -> Result<(), String> {
        let (asked, expected) = (key.to_owned(), key.to_owned());
        self.act(move |_, tx| tx.focus(asked, true));
        self.expect(&format!("{key} takes focus"), move |_, frame| {
            ensure(frame.focus_within(&expected), "focus is elsewhere")
        })
    }

    /// Presses the control keyed `key` from the keyboard: focus, then Space.
    pub(super) fn press(&self, key: &str) -> Result<(), String> {
        self.focus(key)?;
        self.key(Key::Text(" ".to_owned()));
        Ok(())
    }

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
    pub(super) fn expect<H>(&self, what: &str, holds: H) -> Result<(), String>
    where
        H: Fn(&State, &Frame<'_>) -> Result<(), String> + Send + Sync + 'static,
    {
        let holds = Arc::new(holds);
        let deadline = Instant::now() + STEP_TIMEOUT;
        loop {
            match self.check(what, &holds)? {
                Ok(()) => return Ok(()),
                Err(why) if Instant::now() >= deadline => return Err(format!("{what}: {why}")),
                Err(_) => std::thread::sleep(RETRY_DELAY),
            }
        }
    }

    /// Checks that the state and the presented frame keep showing what `holds` asks for
    /// [`HOLD`], failing as `what` the first time they don't.
    pub(super) fn keep<H>(&self, what: &str, holds: H) -> Result<(), String>
    where
        H: Fn(&State, &Frame<'_>) -> Result<(), String> + Send + Sync + 'static,
    {
        let holds = Arc::new(holds);
        let end = Instant::now() + HOLD;
        while Instant::now() < end {
            self.check(what, &holds)?
                .map_err(|why| format!("{what}: {why}"))?;
            std::thread::sleep(RETRY_DELAY);
        }
        Ok(())
    }

    /// `holds` read once against the state and the last presented frame; the outer error fails
    /// the step at once.
    fn check<H>(&self, what: &str, holds: &Arc<H>) -> Result<Result<(), String>, String>
    where
        H: Fn(&State, &Frame<'_>) -> Result<(), String> + Send + Sync + 'static,
    {
        let (sent, answer) = mpsc::channel();
        let holds = Arc::clone(holds);
        self.app.update(move |_, tx| {
            tx.read_elements(move |s: &mut State, elements, _| {
                let _ = sent.send(holds(s, &Frame(elements)));
            });
        });
        let found = answer
            .recv_timeout(STEP_TIMEOUT)
            .map_err(|_| format!("{what}: the window stopped answering"))?;
        self.failures
            .check()
            .map_err(|why| format!("{what}: {why}"))?;
        Ok(found)
    }

    pub(super) fn quit(&self) {
        self.app.quit();
    }
}

pub(super) struct Frame<'a>(&'a [ElementInfo]);

impl Frame<'_> {
    /// Whether the element keyed `key` shows, and is not on its way out.
    pub(super) fn shows(&self, key: &str) -> bool {
        self.keyed(key).next().is_some()
    }

    pub(super) fn text_of(&self, key: &str) -> Option<&str> {
        self.keyed(key).find_map(|element| element.text.as_deref())
    }

    pub(super) fn shows_text_in(&self, key: &str, text: &str) -> bool {
        let shown =
            |element: &&ElementInfo| element.text.as_deref().is_some_and(|t| t.contains(text));
        self.0
            .iter()
            .filter(shown)
            .any(|element| self.inside(element, key))
    }

    pub(super) fn focus_within(&self, key: &str) -> bool {
        self.focused()
            .is_some_and(|element| self.inside(element, key))
    }

    fn focused(&self) -> Option<&ElementInfo> {
        self.0.iter().find(|element| element.focused)
    }

    fn keyed<'k>(&self, key: &'k str) -> impl Iterator<Item = &ElementInfo> + use<'_, 'k> {
        let keyed = move |element: &&ElementInfo| element.key.as_deref() == Some(key);
        self.0
            .iter()
            .filter(keyed)
            .filter(|element| !element.exiting)
    }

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
