//! The world headless runtime tests run in (ADR 0046): the real app over an engine in a temporary
//! folder, onboarded with no agents and an empty library unless it is fresh, with no window, GPU, or tray host: a
//! fake stands in for the menu bar icon. Updates the app
//! sends itself land at the next frame, as they do on the UI thread. The app's tasks run on a
//! single-threaded runtime that only [`World::until`] drives, so a test sees an operation pending
//! for as long as it likes.

use crate::commands::Commands;
use crate::state::{Launch, State, app_on};
use crate::tray::fake::FakeTray;
use rune::rune_json::Value;
use rune::{Cursor, Env, Key, KeyEvent, Mods, Runtime};
use skillbinder_client::Client;
use skillbinder_engine::{Engine, EngineConfig, GitSearch, Logger};
use skillbinder_proto::{AppSnapshot, PreviewState};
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
    engine: Engine,
    pub(crate) commands: Commands,
    pub(crate) tray: FakeTray,
    /// How many times the app's quit hook ran.
    quits: Arc<AtomicUsize>,
    runtime: tokio::runtime::Runtime,
    shown: Option<watch::Sender<Arc<AppSnapshot>>>,
    configure: Configure,
    _folder: tempfile::TempDir,
}

/// What a test changes in its engine's configuration, at each launch.
type Configure = fn(&mut EngineConfig);

impl World {
    /// The app showing what its engine publishes.
    pub(crate) fn live() -> Self {
        Self::live_with(FakeTray::default())
    }

    /// [`World::live`], its icon shown by `tray`.
    pub(crate) fn live_with(tray: FakeTray) -> Self {
        Self::new(None, Launch::Window, tray)
    }

    /// The app showing what its engine publishes, on an engine `configure` changed.
    pub(crate) fn configured(configure: Configure) -> Self {
        let tray = FakeTray::default();
        Self::open(folder(), None, Launch::Window, tray, (true, configure))
    }

    /// The app at its first launch, before onboarding, on an engine `configure` changed.
    pub(crate) fn fresh(configure: Configure) -> Self {
        Self::open(
            folder(),
            None,
            Launch::Window,
            FakeTray::default(),
            (false, configure),
        )
    }

    /// The app started for the `skillbinder` command, with no window.
    pub(crate) fn background() -> Self {
        Self::background_with(FakeTray::default())
    }

    /// The app started with no window, its icon shown by `tray`.
    pub(crate) fn background_with(tray: FakeTray) -> Self {
        Self::new(None, Launch::Background, tray)
    }

    /// The app at its first launch showing only `snapshot`, so its engine takes onboarding's
    /// changes.
    pub(crate) fn onboarding(snapshot: AppSnapshot) -> Self {
        Self::open(
            folder(),
            Some(snapshot),
            Launch::Window,
            FakeTray::default(),
            (false, |_| {}),
        )
    }

    /// The app showing only `snapshot`, whatever its engine publishes.
    pub(crate) fn showing(snapshot: AppSnapshot) -> Self {
        Self::new(Some(snapshot), Launch::Window, FakeTray::default())
    }

    /// [`World::showing`] in a window `size` wide and tall.
    pub(crate) fn showing_in(size: (f32, f32), snapshot: AppSnapshot) -> Self {
        let mut world = Self::showing(snapshot);
        world.rt.set_viewport(size, 1.0);
        world.frame();
        world
    }

    fn new(fixture: Option<AppSnapshot>, launch: Launch, tray: FakeTray) -> Self {
        Self::open(folder(), fixture, launch, tray, (true, |_| {}))
    }

    /// The app again over the same engine folder, as after quitting and launching it again.
    pub(crate) fn relaunch(self) -> Self {
        let Self {
            rt,
            engine,
            runtime,
            configure,
            _folder: folder,
            ..
        } = self;
        drop(rt);
        // The worker holds the library's lock until it ends, as on a real quit.
        if let Err(error) = runtime.block_on(engine.shutdown()) {
            panic!("the world: {error}");
        }
        drop(engine);
        drop(runtime);
        Self::open(
            folder,
            None,
            Launch::Window,
            FakeTray::default(),
            (false, configure),
        )
    }

    fn open(
        folder: tempfile::TempDir,
        fixture: Option<AppSnapshot>,
        launch: Launch,
        tray: FakeTray,
        (onboard, configure): (bool, Configure),
    ) -> Self {
        let failed = |error: &dyn std::fmt::Display| -> ! { panic!("the world: {error}") };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap_or_else(|error| failed(&error));
        let path = folder.path();
        let mut config = EngineConfig::isolated(path.join("data"), path.join("home"));
        // An app showing a fixture's snapshot must never have its engine fetch what it names.
        let offline = onboard && fixture.is_some();
        if offline {
            config.git_search = GitSearch::Directory(path.join("no-git"));
        }
        configure(&mut config);
        let log = Logger::open_session(&config).unwrap_or_else(|error| failed(&error));
        let engine = Engine::open(config, log).unwrap_or_else(|error| failed(&error));
        let client = runtime
            .block_on(async {
                if onboard {
                    if offline {
                        engine.skip_git().await?;
                    }
                    engine
                        .choose_agents(BTreeSet::new(), BTreeSet::new())
                        .await?;
                    engine.finish_onboarding(None).await?;
                }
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
        rt.enable_key_warnings();
        rt.frame(FRAME);
        Self {
            rt,
            engine,
            commands,
            tray,
            quits,
            runtime,
            shown,
            configure,
            _folder: folder,
        }
    }

    /// What counts the engine's completed scans.
    pub(crate) fn scans(&self) -> impl Fn() -> u64 + use<> {
        let engine = self.engine.clone();
        move || engine.completed_scans().unwrap_or_default()
    }

    /// How the engine's open preview goes, whatever snapshot the app shows.
    pub(crate) fn engine_preview(&self) -> Option<PreviewState> {
        let preview = self.engine.current_explore().preview;
        preview.map(|preview| preview.state)
    }

    /// How many times the app's quit hook ran.
    pub(crate) fn quits(&self) -> usize {
        self.quits.load(Ordering::SeqCst)
    }

    /// The next frame, which fails on siblings Rune can't tell apart: a page whose elements come
    /// and go keys them, or the others lose their focus and state.
    pub(crate) fn frame(&mut self) {
        self.rt.frame(FRAME);
        let warnings = self.rt.key_warnings().unwrap_or_default();
        assert!(warnings.is_empty(), "{}", warnings.join("\n"));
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

    /// The cursor with the pointer over the middle of the element keyed `key`.
    pub(crate) fn cursor_over(&mut self, key: &str) -> Cursor {
        let Some((x, y)) = self.rt.find(key) else {
            panic!("{key} is not on screen");
        };
        self.rt.pointer_move(x, y);
        self.frame();
        self.rt.cursor()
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

    /// The tooltip of the element keyed `key`.
    pub(crate) fn help_of(&self, key: &str) -> Option<String> {
        let elements = self.rt.elements();
        let keyed = |element: &&rune::ElementInfo| element.key.as_deref() == Some(key);
        elements
            .iter()
            .filter(keyed)
            .find_map(|element| element.help.clone())
    }

    /// Whether the element keyed `key` reads to assistive technology as having `state`, such
    /// as `checked`.
    pub(crate) fn has_state(&self, key: &str, state: &str) -> bool {
        let tree = self.rt.accessibility_json();
        accessible(&tree, key).is_some_and(|node| {
            let states = node["states"].as_array();
            states.is_some_and(|states| states.iter().any(|shown| shown == state))
        })
    }

    /// What assistive technology reads as the description of the element keyed `key`.
    pub(crate) fn description_of(&self, key: &str) -> Option<String> {
        let tree = self.rt.accessibility_json();
        let node = accessible(&tree, key)?;
        node["description"].as_str().map(str::to_owned)
    }

    /// What assistive technology names the element keyed `key`, such as a button's label.
    pub(crate) fn name_of(&self, key: &str) -> Option<String> {
        let elements = self.rt.elements();
        let keyed = |element: &&rune::ElementInfo| element.key.as_deref() == Some(key);
        elements
            .iter()
            .filter(|element| !element.exiting)
            .find(keyed)
            .and_then(|element| element.accessible_name.clone())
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

    /// Whether assistive technology reads the element with keyboard focus, if any, as focused:
    /// false when focus sits in a subtree hidden from it.
    pub(crate) fn focus_announced(&self) -> bool {
        fn focused(node: &Value) -> bool {
            let states = node["states"].as_array();
            let children = node["children"].as_array();
            states.is_some_and(|states| states.iter().any(|state| state == "focused"))
                || children.is_some_and(|children| children.iter().any(focused))
        }
        let elements = self.rt.elements();
        !elements.iter().any(|element| element.focused) || focused(&self.rt.accessibility_json())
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

/// The node keyed `key` in accessibility tree `node`.
fn accessible<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node["key"] == key {
        return Some(node);
    }
    let children = node["children"].as_array()?;
    children.iter().find_map(|child| accessible(child, key))
}

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|error| panic!("the world: {error}"))
}
