//! A stand-in for Rune's tray in headless tests, which run off the main thread and with no tray
//! host: it keeps what the app drew and its event sink, so a test reads the menu and clicks it.

use super::{Events, Icon, ShowIcon};
use rune::{TrayError, TrayEvent, TrayIcon, TrayItem, TraySpec};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Clone, Default)]
pub(crate) struct FakeTray(Arc<Mutex<Seen>>);

struct Seen {
    /// Icons up now; one comes down when the app drops it.
    up: usize,
    /// Menus the app sent: at show, then each `set_menu`.
    sent: usize,
    menu: Vec<TrayItem>,
    icon: Option<TrayIcon>,
    host: Option<bool>,
    /// Whether the system refuses to show an icon.
    refuses: bool,
    menu_on_primary_click: bool,
    events: Option<Arc<Events>>,
}

impl Default for Seen {
    fn default() -> Self {
        Self {
            up: 0,
            sent: 0,
            menu: Vec::new(),
            icon: None,
            // As on macOS, where the status item shows from the start.
            host: Some(true),
            refuses: false,
            menu_on_primary_click: false,
            events: None,
        }
    }
}

impl FakeTray {
    /// A tray whose host Rune doesn't know yet, as on Linux until its first answer.
    pub(crate) fn unhosted() -> Self {
        let tray = Self::default();
        tray.seen().host = None;
        tray
    }

    /// Whether the system refuses to show an icon from now on.
    pub(crate) fn refuse(&self, refuses: bool) {
        self.seen().refuses = refuses;
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn show_icon(&self) -> ShowIcon {
        let fake = self.clone();
        Box::new(move |spec: TraySpec, events| {
            let mut seen = fake.seen();
            if seen.refuses {
                return Err(TrayError::Unsupported);
            }
            seen.up += 1;
            seen.sent += 1;
            seen.menu = spec.menu;
            seen.icon = Some(spec.icon);
            seen.menu_on_primary_click = spec.menu_on_primary_click;
            seen.events = Some(Arc::new(events));
            Ok(Box::new(Shown(fake.clone())))
        })
    }

    /// Whether an icon is up.
    pub(crate) fn up(&self) -> bool {
        self.seen().up > 0
    }

    pub(crate) fn sent(&self) -> usize {
        self.seen().sent
    }

    pub(crate) fn icon(&self) -> Option<TrayIcon> {
        self.seen().icon.clone()
    }

    pub(crate) fn menu_on_primary_click(&self) -> bool {
        self.seen().menu_on_primary_click
    }

    /// Each row as text: `[x]` or `[ ]` for a check, its label, `(off)` when it can't be picked,
    /// `⌘Q` for Quit's shortcut, and `---` for a separator.
    pub(crate) fn rows(&self) -> Vec<String> {
        self.seen().menu.iter().map(row).collect()
    }

    /// Picks the item `id`, as a click on it does.
    pub(crate) fn pick(&self, id: &str) {
        self.send(TrayEvent::Menu(id.to_owned()));
    }

    /// A tray host starts or stops showing the icon.
    pub(crate) fn host(&self, shown: bool) {
        self.seen().host = Some(shown);
        self.send(TrayEvent::HostChanged(shown));
    }

    pub(crate) fn send(&self, event: TrayEvent) {
        let events = self.seen().events.clone();
        if let Some(events) = events {
            events(event);
        }
    }
}

fn row(item: &TrayItem) -> String {
    let shortcut = item.key_equivalent_shortcut().map_or("", |_| " ⌘Q");
    let item = match item {
        TrayItem::KeyEquivalent { item, .. } => item.as_ref(),
        item => item,
    };
    let (check, label, enabled) = match item {
        TrayItem::Action { label, enabled, .. } => ("", label, *enabled),
        TrayItem::Check {
            label,
            enabled,
            checked,
            ..
        } => (if *checked { "[x] " } else { "[ ] " }, label, *enabled),
        _ => return "---".to_owned(),
    };
    let off = if enabled { "" } else { " (off)" };
    format!("{check}{label}{off}{shortcut}")
}

struct Shown(FakeTray);

impl Icon for Shown {
    fn set_menu(&self, menu: Vec<TrayItem>) {
        let mut seen = self.0.seen();
        seen.sent += 1;
        seen.menu = menu;
    }

    fn set_icon(&self, icon: TrayIcon) -> Result<(), TrayError> {
        self.0.seen().icon = Some(icon);
        Ok(())
    }

    fn host_shown(&self) -> Option<bool> {
        self.0.seen().host
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        self.0.seen().up -= 1;
    }
}
