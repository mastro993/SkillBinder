//! The world headless runtime tests run in (ADR 0046): the real app over an engine in a temporary
//! folder, onboarded with no agents and an empty library, with no window, GPU, or tray host: a
//! fake stands in for the menu bar icon. Updates the app
//! sends itself land at the next frame, as they do on the UI thread. The app's tasks run on a
//! single-threaded runtime that only [`World::until`] drives, so a test sees an operation pending
//! for as long as it likes.

use crate::commands::Commands;
use crate::state::{Launch, State, app_on};
use crate::tray::fake::FakeTray;
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use skillbinder_client::Client;
use skillbinder_engine::{Engine, EngineConfig, Logger};
use skillbinder_proto::AppSnapshot;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::watch;

const SIZE: (f32, f32) = (1180.0, 728.0);
const FRAME: f64 = 1.0 / 60.0;
const PATIENCE: Duration = Duration::from_secs(20);

pub(crate) struct World {
    pub(crate) rt: Runtime<State>,
    _engine: Engine,
    pub(crate) commands: Commands,
    pub(crate) tray: FakeTray,
    /// How many times the app's quit hook ran.
    quits: Arc<AtomicUsize>,
    runtime: tokio::runtime::Runtime,
    shown: Option<watch::Sender<Arc<AppSnapshot>>>,
    _folder: tempfile::TempDir,
}

impl World {
    /// The app showing what its engine publishes.
    pub(crate) fn live() -> Self {
        Self::new(None, Launch::Window, FakeTray::default())
    }

    /// The app started for the `skillbinder` command, with no window.
    pub(crate) fn background() -> Self {
        Self::background_with(FakeTray::default())
    }

    /// The app started with no window, its icon shown by `tray`.
    pub(crate) fn background_with(tray: FakeTray) -> Self {
        Self::new(None, Launch::Background, tray)
    }

    /// The app showing only `snapshot`, whatever its engine publishes.
    pub(crate) fn showing(snapshot: AppSnapshot) -> Self {
        Self::new(Some(snapshot), Launch::Window, FakeTray::default())
    }

    fn new(fixture: Option<AppSnapshot>, launch: Launch, tray: FakeTray) -> Self {
        let failed = |error: &dyn std::fmt::Display| -> ! { panic!("the world: {error}") };
        let folder = tempfile::tempdir().unwrap_or_else(|error| failed(&error));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap_or_else(|error| failed(&error));
        let path = folder.path();
        let config = EngineConfig::isolated(path.join("data"), path.join("home"));
        let log = Logger::open_session(&config).unwrap_or_else(|error| failed(&error));
        let engine = Engine::open(config, log).unwrap_or_else(|error| failed(&error));
        let client = runtime
            .block_on(async {
                engine
                    .choose_agents(BTreeSet::new(), BTreeSet::new())
                    .await?;
                engine.finish_onboarding(None).await?;
                Client::new(engine.clone(), tokio::runtime::Handle::current()).await
            })
            .unwrap_or_else(|error| failed(&error));
        let (shown, snapshots) = match fixture {
            Some(snapshot) => {
                let (shown, snapshots) = watch::channel(Arc::new(snapshot));
                (Some(shown), snapshots)
            }
            None => (None, client.subscribe()),
        };
        let quits = Arc::new(AtomicUsize::new(0));
        let quit = Arc::clone(&quits);
        let on_quit = Box::new(move |_: &State| {
            quit.fetch_add(1, Ordering::SeqCst);
        });
        let app = app_on(client, snapshots, launch, on_quit, tray.show_icon());
        let commands = Commands::new(app.handle());
        let mut rt = app.headless_runtime(SIZE, Env::new(false, 1.0));
        rt.frame(FRAME);
        Self {
            rt,
            _engine: engine,
            commands,
            tray,
            quits,
            runtime,
            shown,
            _folder: folder,
        }
    }

    /// How many times the app's quit hook ran.
    pub(crate) fn quits(&self) -> usize {
        self.quits.load(Ordering::SeqCst)
    }

    pub(crate) fn frame(&mut self) {
        self.rt.frame(FRAME);
    }

    /// Frames until `seconds` have passed on the window's clock.
    pub(crate) fn pass(&mut self, seconds: f64) {
        for _ in 0..(seconds / FRAME).ceil() as usize {
            self.frame();
        }
    }

    /// Shows `snapshot` in place of the one a [`World::showing`] app shows, from the next frame.
    pub(crate) fn publish(&mut self, snapshot: AppSnapshot) {
        let Some(shown) = &self.shown else {
            panic!("only a world showing a snapshot takes another");
        };
        shown.send_replace(Arc::new(snapshot));
        self.frame();
    }

    /// Runs the app's tasks and frames until `done` holds; fails naming `what`.
    pub(crate) fn until(&mut self, what: &str, done: impl Fn(&Runtime<State>) -> bool) {
        let deadline = Instant::now() + PATIENCE;
        while !done(&self.rt) {
            assert!(Instant::now() < deadline, "never: {what}");
            let rest = async { tokio::time::sleep(Duration::from_millis(5)).await };
            self.runtime.block_on(rest);
            self.frame();
        }
    }

    pub(crate) fn block_on<T>(&self, work: impl Future<Output = T>) -> T {
        self.runtime.block_on(work)
    }

    pub(crate) fn press(&mut self, key: Key) {
        self.rt.key(KeyEvent {
            key,
            mods: Mods::NONE,
        });
        self.frame();
    }

    /// Whether the element keyed `key` shows, and is not on its way out.
    pub(crate) fn shows(&self, key: &str) -> bool {
        let elements = self.rt.elements();
        let keyed = |element: &rune::ElementInfo| element.key.as_deref() == Some(key);
        elements
            .iter()
            .any(|element| keyed(element) && !element.exiting)
    }

    /// Whether the element keyed `key` plays its exit transition.
    pub(crate) fn leaving(&self, key: &str) -> bool {
        let elements = self.rt.elements();
        let keyed = |element: &rune::ElementInfo| element.key.as_deref() == Some(key);
        elements
            .iter()
            .any(|element| keyed(element) && element.exiting)
    }

    pub(crate) fn text_of(&self, key: &str) -> Option<String> {
        let elements = self.rt.elements();
        let keyed = |element: &&rune::ElementInfo| element.key.as_deref() == Some(key);
        elements
            .iter()
            .filter(keyed)
            .find_map(|element| element.text.clone())
    }

    /// Whether an element shows exactly `text`.
    pub(crate) fn shows_text(&self, text: &str) -> bool {
        let elements = self.rt.elements();
        elements
            .iter()
            .any(|element| element.text.as_deref() == Some(text))
    }

    pub(crate) fn disabled(&self, key: &str) -> bool {
        let elements = self.rt.elements();
        let keyed = |element: &&rune::ElementInfo| element.key.as_deref() == Some(key);
        elements
            .iter()
            .filter(keyed)
            .any(|element| element.disabled)
    }

    pub(crate) fn focus_within(&self, key: &str) -> bool {
        let elements = self.rt.elements();
        let Some(focused) = elements.iter().find(|element| element.focused) else {
            return false;
        };
        let keyed = |element: &&rune::ElementInfo| element.key.as_deref() == Some(key);
        elements.iter().filter(keyed).any(|outer| {
            let rest = focused.path.strip_prefix(outer.path.as_str());
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }

    /// The keys shown that start with `prefix`, in tree order.
    pub(crate) fn keys(&self, prefix: &str) -> Vec<String> {
        let elements = self.rt.elements();
        let shown = elements.into_iter().filter(|element| !element.exiting);
        let keys = shown.filter_map(|element| element.key);
        keys.filter(|key| key.starts_with(prefix)).collect()
    }
}
