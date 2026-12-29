//! The app's one state (ADR 0043): what lives from launch to quit, with or without a window, and
//! the window's part inside it, which opening the window creates and closing it drops.

mod gate;
mod nav;
mod ui;

pub(crate) use gate::{Change, Gate};
pub(crate) use nav::{Nav, Route};
pub(crate) use ui::Ui;

use crate::dialogs::DialogState;
use crate::dialogs::skill_detail::Preview;
use crate::images::Images;
use crate::pages::Pages;
use crate::shell::sidebar;
use crate::tray::{self, ShowIcon, TrayState};
use rune::machine::Seq;
use rune::{App, AppHandle, AppSpec, CloseResponse, ColorScheme, MenuItem, Titlebar, Tx, Waker};
use rune_kit::diff::DiffState;
use skillbinder_client::Client;
use skillbinder_design::{FONT_FAMILIES, TRAFFIC_LIGHTS_ORIGIN, tokens::space};
use skillbinder_proto::{AppError, AppSnapshot, UpdateOutcome};
use std::collections::BTreeSet;
use std::sync::Arc;
use tokio::sync::watch;

/// The window's size at launch, and the smallest it resizes to, in points: layout measured from
/// the approved shell prototype.
const WINDOW_SIZE: (f32, f32) = (1180.0, 728.0);
const MIN_WINDOW_SIZE: (f32, f32) = (860.0, 588.0);

/// What the executable runs once the app starts to quit: the engine's drain, and what ends the
/// process after it. It runs once, on the UI thread, before any window closes for the quit.
pub type OnQuit = Box<dyn FnOnce(&State)>;

/// What the state reaches the world through: the app, the client, the client's snapshots, and
/// the system tray.
pub struct Services {
    pub(crate) app: AppHandle<State>,
    pub(crate) client: Client,
    snapshots: watch::Receiver<Arc<AppSnapshot>>,
    on_quit: Option<OnQuit>,
    pub(crate) show_icon: ShowIcon,
}

/// How the app starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    /// With its window, on Library.
    Window,
    /// For the `skillbinder` command (ADR 0022): no window and, on macOS, no Dock icon.
    Background,
}

/// Everything the app shows and runs.
pub struct State {
    pub(crate) svc: Services,
    pub(crate) snapshot: Arc<AppSnapshot>,
    pub(crate) gate: Gate,
    pub(crate) tray: TrayState,
    pub(crate) attempts: Seq,
    /// The sidebar's width, whether it shows, and its folded sections.
    pub(crate) sidebar: crate::shell::sidebar::Layout,
    /// The preferences asked for and not yet saved.
    pub(crate) prefs: crate::preferences::Writes,
    /// Light, dark, or the system's, as the window's own chrome last took it.
    pub(crate) scheme: ColorScheme,
    /// What this launch asked and said by itself.
    pub(crate) said: crate::notices::Said,
    /// The global skill directories whose agents Settings turned off since launch.
    pub(crate) agents_turned_off: BTreeSet<String>,
    /// Workspaces' icons and creators' avatars, decoded off the UI thread.
    pub(crate) images: Images,
    /// The changes the update review shows, or showed last.
    pub(crate) diff: DiffState,
    /// The preview Explore's detail dialog shows, or showed last.
    pub(crate) preview: Preview,
    /// Commands connected now, and requests still running (ADR 0022).
    pub(crate) connected: usize,
    open_failed: Option<String>,
    /// The window opened at launch has yet to show; should Rune fail to create it, the app quits
    /// as failed.
    opening: bool,
    pub(crate) window: Option<WindowState>,
    /// What a native check holds on screen (ADR 0046).
    #[cfg(feature = "native-test")]
    pub(crate) holds: crate::test_controls::Holds,
}

#[derive(Default)]
pub(crate) struct WindowState {
    pub(crate) nav: Nav,
    pub(crate) pages: Pages,
    pub(crate) dialog: DialogState,
    /// The progress strip of the blocking change, until it ends (ADR 0007).
    pub(crate) strip: Option<crate::strip::Strip>,
    pub(crate) toast: Option<crate::toasts::Toast>,
    pub(crate) notices: crate::notices::Notices,
    /// What the sidebar edits: its name fields, drags, and row menu.
    pub(crate) sidebar: crate::shell::sidebar::Edits,
    /// Why the window's last change did not take effect, until a page or a change replaces it.
    pub(crate) error: Option<AppError>,
    /// The last update's outcome, of Update all from the window or the menu or of one skill's
    /// review, until the page changes.
    pub(crate) update_outcome: Option<UpdateOutcome>,
    /// The copies that asked the user already, so the review opens by itself once for each.
    pub(crate) asked: Vec<crate::dialogs::copies_review::Asked>,
    /// What onboarding keeps while it shows in place of the shell (ADR 0010).
    pub(crate) onboarding: crate::onboarding::Frame,
    /// What installing Git waits on (ADR 0011).
    pub(crate) git: crate::git_setup::GitSetup,
    /// The command copied last, while its Copy says so.
    pub(crate) copied: Option<crate::copied::Copied>,
    /// The window lost focus since the app last refreshed.
    left_focus: bool,
}

/// The app on `client`, starting as `launch` says; `on_quit` runs as it quits.
///
/// It runs on with no window while the menu bar icon shows (ADR 0020), which it puts up before it
/// runs, so this is called on the main thread.
pub fn app(client: Client, launch: Launch, on_quit: OnQuit) -> App<State> {
    let snapshots = client.subscribe();
    app_on(
        client,
        snapshots,
        launch,
        on_quit,
        Box::new(tray::system_tray),
    )
}

pub(crate) fn app_on(
    client: Client,
    snapshots: watch::Receiver<Arc<AppSnapshot>>,
    launch: Launch,
    on_quit: OnQuit,
    show_icon: ShowIcon,
) -> App<State> {
    let spec = AppSpec::<State> {
        setup: Some(setup),
        poll: Some(poll),
        min_size: Some(MIN_WINDOW_SIZE),
        families: FONT_FAMILIES,
        ..AppSpec::without_init("SkillBinder", WINDOW_SIZE, crate::shell::view)
    };
    let (x, y) = TRAFFIC_LIGHTS_ORIGIN;
    let mut app = App::new(spec)
        .keep_running()
        .titlebar(Titlebar::new(space::HEADER).traffic_lights(x, y))
        .on_close_request(on_close_request)
        .on_close(on_close)
        .on_reopen(on_reopen)
        .on_focus(on_focus)
        .on_quit(quit);
    let ready = app.handle();
    app = app.on_ready(move |_| ready.update(|s, _| s.opening = false));
    for item in menu() {
        app = app.menu_item(item);
    }
    if launch == Launch::Background {
        app = app.windowless().accessory();
    }
    let snapshot = snapshots.borrow().clone();
    let sidebar = crate::shell::sidebar::Layout::new(&snapshot.preferences);
    let mut said = crate::notices::Said::default();
    let window = (launch == Launch::Window).then(|| WindowState::open(&snapshot, &mut said));
    let mut state = State {
        snapshot,
        svc: Services {
            app: app.handle(),
            client,
            snapshots,
            on_quit: Some(on_quit),
            show_icon,
        },
        gate: Gate::default(),
        tray: TrayState::default(),
        attempts: Seq::new(),
        sidebar,
        prefs: crate::preferences::Writes::default(),
        scheme: ColorScheme::default(),
        said,
        agents_turned_off: BTreeSet::new(),
        images: Images::default(),
        diff: DiffState::default(),
        preview: Preview::default(),
        connected: 0,
        open_failed: None,
        opening: launch == Launch::Window,
        window,
        #[cfg(feature = "native-test")]
        holds: crate::test_controls::Holds::default(),
    };
    tray::follow(&mut state);
    crate::appearance::follow(&mut state);
    app.with_state(state)
}

/// The app menu's items: View > Toggle Sidebar (⌘B), Go > Back (⌘[) and Go > Forward (⌘]).
pub(crate) fn menu() -> [MenuItem<State>; 3] {
    let item = |menu: &str, title: &str, shortcut: &str, action: fn(&mut State, &mut Tx)| {
        let item = MenuItem::new(title, action).menu(menu);
        match shortcut.parse() {
            Ok(shortcut) => item.key_equivalent(shortcut),
            Err(_) => item,
        }
    };
    [
        item("View", "Toggle Sidebar", "mod+b", sidebar::toggle),
        item("Go", "Back", "mod+[", sidebar::go_back),
        item("Go", "Forward", "mod+]", sidebar::go_forward),
    ]
}

fn setup(s: &mut State, waker: Waker) {
    s.images.start(waker.clone(), &s.snapshot);
    let mut snapshots = s.svc.snapshots.clone();
    s.svc.client.runtime().spawn(async move {
        while snapshots.changed().await.is_ok() {
            waker();
        }
    });
}

/// Takes the newest snapshot, runs the frame at `clock` of the strip, the toast, and whatever else
/// keeps time, and follows the snapshot and the gate in the menu bar menu (ADR 0047).
fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    if let Some(reason) = s.svc.app.window_error()
        && window_failed(s, reason, tx)
    {
        return false;
    }
    s.images.settle();
    let latest = s.svc.snapshots.borrow().clone();
    let changed = !Arc::ptr_eq(&latest, &s.snapshot);
    if changed {
        let finished = crate::pages::library::updates::finished(&s.snapshot, &latest).cloned();
        let previous = std::mem::replace(&mut s.snapshot, latest);
        s.images.follow(&s.snapshot);
        let (mut arrived, mut moved) = (false, false);
        if let Some(window) = &mut s.window {
            arrived = window.follow_route(&previous, &s.snapshot);
            moved = crate::pages::plugins::moved(window, &previous, &s.snapshot);
            window.pages.follow(&s.snapshot);
            window.dialog.follow(&s.snapshot);
        }
        if arrived {
            crate::pages::plugins::opened(s);
        } else if moved {
            crate::pages::plugins::read(s);
        }
        crate::pages::skill::follow(s, &previous);
        crate::onboarding::follow(s, &previous);
        crate::git_setup::follow(s, &previous);
        crate::pages::sync::follow(s, &previous);
        if let Some(outcome) = finished {
            crate::skill_updates::show_outcome(s, outcome);
        }
    }
    let shown = |s: &State| {
        let window = s.window.as_ref();
        window.map(|window| (window.strip.clone(), window.toast.clone()))
    };
    let before = shown(s);
    crate::strip::tick(s, clock, tx);
    crate::notices::tick(s, tx);
    crate::toasts::tick(s, clock, tx);
    let prompted = crate::dialogs::copies_review::prompt(s);
    let moved = shown(s) != before;
    let stepped = crate::onboarding::tick(s, clock, tx);
    crate::git_setup::tick(s, clock, tx);
    let uncopied = crate::copied::tick(s, clock, tx);
    crate::pages::explore::tick(s, clock, tx);
    let lists = crate::dialogs::add_repository::tick(s, clock, tx);
    crate::dialogs::skill_detail::follow(s);
    crate::appearance::follow(s);
    tray::follow(s);
    changed || moved || prompted || stepped || uncopied || lists
}

/// The window gained or lost the focus. Regaining it refreshes the app, as launch does, since
/// skills, agents, and Git may have changed outside it.
fn on_focus(s: &mut State, focused: bool, _: &mut Tx) {
    let Some(window) = &mut s.window else {
        return;
    };
    if !focused {
        window.left_focus = true;
        return;
    }
    if std::mem::take(&mut window.left_focus) {
        s.svc.client.refresh_app();
        // Before the library exists the refresh does not look for Git.
        crate::git_setup::check_now(s);
        crate::pages::settings::refocused(s);
    }
}

/// Closing the window while a command needs the app hides it instead, so the app runs on for
/// the command and quits once nothing needs it (ADR 0022).
fn on_close_request(s: &mut State, _: &mut Tx) -> CloseResponse {
    if s.connected == 0 {
        return CloseResponse::Close;
    }
    s.svc.app.hide();
    s.leave_window();
    CloseResponse::Defer
}

fn on_close(s: &mut State, _: &mut Tx) {
    s.leave_window();
    if !rune::quitting() {
        s.quit_if_unseen();
    }
}

/// The Dock icon clicked, or the app opened again, with no window showing: the window opens on
/// Library. Rune's own reopen never shows a window of an app started in the background.
fn on_reopen(s: &mut State, visible: bool, _: &mut Tx) -> bool {
    if visible {
        return false;
    }
    s.open_window();
    true
}

/// The window could not open. At launch the app quits as failed, once drained, which
/// `keep_running` keeps Rune from doing itself; a window opened later leaves the app running.
/// Answers whether the app quits.
fn window_failed(s: &mut State, reason: String, tx: &mut Tx) -> bool {
    if !std::mem::take(&mut s.opening) {
        return false;
    }
    s.open_failed = Some(reason);
    quit(s, tx);
    true
}

fn quit(s: &mut State, _: &mut Tx) {
    if let Some(on_quit) = s.svc.on_quit.take() {
        on_quit(s);
    }
}

impl State {
    /// Why the window could not open, if it failed to.
    pub fn open_failed(&self) -> Option<&str> {
        self.open_failed.as_deref()
    }

    /// Quits when nothing shows the app and nothing needs it.
    pub fn quit_if_unseen(&self) {
        if self.unseen() {
            self.svc.app.quit();
        }
    }

    /// No window, no menu bar icon that a tray host shows (ADR 0020), and no command connected or
    /// running (ADR 0022).
    pub(crate) fn unseen(&self) -> bool {
        self.window.is_none() && !self.tray.shows() && self.connected == 0
    }

    /// Shows the window, on Library unless it shows already. A window opened while a blocking
    /// change runs shows its strip.
    pub(crate) fn open_window(&mut self) {
        if self.window.is_none() {
            let mut window = WindowState::open(&self.snapshot, &mut self.said);
            crate::strip::adopt(&mut window, &self.gate, &self.snapshot);
            self.window = Some(window);
        }
        self.svc.app.set_dock_icon(true);
        self.svc.app.open();
    }

    /// Shows `error` in the window's error notice, if a window shows.
    pub(crate) fn show_error(&mut self, error: AppError) {
        if let Some(window) = &mut self.window {
            window.error = Some(error);
        }
    }

    /// Forgets the window's part, ending its strip: a change that still runs finishes without
    /// one. While the icon shows, the Dock icon goes with the window.
    fn leave_window(&mut self) {
        self.window = None;
        if self.gate.change == Some(Change::Showing) {
            self.gate.change = None;
        }
        if self.tray.shows() {
            self.svc.app.set_dock_icon(false);
        }
    }

    /// Moves the window's page as `step` says, closing what belongs to the page left, the error
    /// included; a page whose subject is gone falls back. The progress strip, and a dialog whose
    /// operation runs, hold the window's page.
    pub(crate) fn navigate(&mut self, step: impl FnOnce(&mut Nav) -> bool) {
        if let Some(window) = &mut self.window
            && window.strip.is_none()
            && !window.dialog.holds()
            && step(&mut window.nav)
        {
            let requested = window.nav.route().clone();
            window.nav.follow(&self.snapshot);
            crate::pages::plugins::fell_back(window, &requested);
            window.leave_page();
            window.dialog = DialogState::None;
            window.error = None;
            crate::pages::skill::opened(self);
            crate::pages::plugins::opened(self);
            crate::pages::settings::opened(self);
            crate::pages::explore::opened(self);
            crate::pages::sync::opened(self);
        }
    }
}

impl WindowState {
    /// A window on Library, the launch's first one asking what the launch asks before anything
    /// else.
    fn open(snapshot: &AppSnapshot, said: &mut crate::notices::Said) -> Self {
        let dialog = match std::mem::replace(&mut said.asked_first, true) {
            true => DialogState::None,
            false => crate::dialogs::first_launch::first(&snapshot.app_update),
        };
        Self {
            dialog,
            ..Self::default()
        }
    }

    /// Follows `snapshot` from `previous`: a plugin's page follows its plugin or keeps it, and a
    /// page whose subject is gone falls back, a plugin's to Library's Plugins tab. Returns whether
    /// the page changed.
    fn follow_route(&mut self, previous: &AppSnapshot, snapshot: &AppSnapshot) -> bool {
        let shown = self.nav.route().clone();
        if !crate::pages::plugins::follow(self, previous, snapshot) {
            self.nav.follow(snapshot);
        }
        crate::pages::plugins::fell_back(self, &shown);
        let changed = self.nav.route() != &shown;
        if changed {
            self.leave_page();
        }
        changed
    }

    /// Drops what belongs to the page the window left.
    fn leave_page(&mut self) {
        self.update_outcome = None;
        self.pages.leave();
    }
}

#[cfg(test)]
mod tests;
