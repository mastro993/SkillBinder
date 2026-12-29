//! The menu bar (macOS) or system tray (Windows, Linux) icon and its menu (ADR 0020, 0047). It
//! shows while `Preferences.show_in_tray` is on. `poll` follows the preference and draws the menu
//! when it differs from the drawn one. The icon's events reach the state through
//! `AppHandle::update`, on the UI thread, with or without a window.

mod dispatch;
pub(crate) use dispatch::activate_preset;
mod icon;
mod menu;

use crate::state::State;
use menu::{TrayAction, TrayMenu};
use rune::{DesktopSettingWatch, Tray, TrayError, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx};
use std::sync::Arc;

/// What draws a shown icon: Rune's tray, or a headless test's stand-in.
pub(crate) trait Icon {
    fn set_menu(&self, menu: Vec<TrayItem>);
    fn set_icon(&self, icon: TrayIcon) -> Result<(), TrayError>;
    /// Whether a tray host shows the icon; `None` while Linux doesn't know yet.
    fn host_shown(&self) -> Option<bool>;
}

/// Where the icon's events go. It runs on the tray's own thread, or on macOS the main thread.
pub(crate) type Events = Box<dyn Fn(TrayEvent) + Send + Sync>;

/// Shows an icon as its spec says, sending its events on: [`system_tray`] in the app.
pub(crate) type ShowIcon = Box<dyn Fn(TraySpec, Events) -> Result<Box<dyn Icon>, TrayError>>;

/// The icon, while the switch is on.
#[derive(Default)]
pub(crate) struct TrayState {
    shown: Shown,
    /// Whether the desktop is dark, as Linux's appearance portal or the Windows taskbar last said.
    dark: bool,
}

#[derive(Default)]
enum Shown {
    #[default]
    Off,
    On {
        icon: Box<dyn Icon>,
        drawn: Drawn,
        /// Whether a tray host shows it, as Rune last said.
        hosted: bool,
    },
    /// Rune could not show it; turning the switch off and on tries again.
    Unavailable,
}

/// What the icon shows now, so an unchanged menu costs a comparison.
struct Drawn {
    menu: TrayMenu,
    dark: bool,
    /// Send the menu at the next draw even unchanged: a Qt host such as KDE's ticks a check
    /// item when it is clicked, and a click the app refuses, such as on the active preset,
    /// leaves the model as it was.
    resend: bool,
}

impl TrayState {
    /// Whether a tray host shows the icon, so the app may run with no window (ADR 0020).
    pub(crate) fn shows(&self) -> bool {
        matches!(&self.shown, Shown::On { icon, .. } if icon.host_shown() == Some(true))
    }
}

/// Shows the icon while the switch is on, and removes it at once when it turns off, which with
/// no window open quits (spec rule 5); then draws what changed.
pub(crate) fn follow(s: &mut State) {
    match (&s.tray.shown, s.snapshot.preferences.show_in_tray) {
        (Shown::Off, true) => s.tray.shown = show(s),
        (Shown::On { .. }, false) => {
            s.tray.shown = Shown::Off;
            s.quit_if_unseen();
        }
        (Shown::Unavailable, false) => s.tray.shown = Shown::Off,
        _ => {}
    }
    draw(s);
}

fn show(s: &State) -> Shown {
    let menu = TrayMenu::new(&s.snapshot, &s.gate);
    let dark = s.tray.dark;
    let app = s.svc.app.clone();
    let events: Events = Box::new(move |event| app.update(move |s, tx| receive(s, event, tx)));
    let shown = icon::icon(dark, menu.dot).and_then(|icon| {
        let spec = TraySpec::new("skillbinder", "SkillBinder", icon)
            .tooltip("SkillBinder")
            .menu(menu.drawn())
            // D8: on Windows a left click opens the window, and only a right click the menu.
            .menu_on_primary_click(!cfg!(windows));
        (s.svc.show_icon)(spec, events)
    });
    match shown {
        Ok(icon) => Shown::On {
            hosted: icon.host_shown() == Some(true),
            icon,
            drawn: Drawn {
                menu,
                dark,
                resend: false,
            },
        },
        Err(error) => {
            log::warn!("The menu bar icon can't show: {error}");
            Shown::Unavailable
        }
    }
}

/// Sets the menu when it differs from the drawn one, and the glyph when its dot or the desktop's
/// appearance changed. A menu open on macOS shows the change at its next open (rune#10215).
fn draw(s: &mut State) {
    let Shown::On { icon, drawn, .. } = &mut s.tray.shown else {
        return;
    };
    let menu = TrayMenu::new(&s.snapshot, &s.gate);
    let dark = s.tray.dark;
    if drawn.resend || menu.items != drawn.menu.items {
        icon.set_menu(menu.drawn());
    }
    if (menu.dot, dark) != (drawn.menu.dot, drawn.dark) {
        // The artwork's tests check it decodes; a platform that refuses it keeps the glyph shown.
        let _ = icon::icon(dark, menu.dot).and_then(|glyph| icon.set_icon(glyph));
    }
    *drawn = Drawn {
        menu,
        dark,
        resend: false,
    };
}

fn receive(s: &mut State, event: TrayEvent, tx: &mut Tx) {
    match event {
        TrayEvent::Menu(id) => {
            if let Some(action) = TrayAction::from_id(&id) {
                dispatch::dispatch(s, action, tx);
            }
            if let Shown::On { drawn, .. } = &mut s.tray.shown {
                drawn.resend = true;
            }
            draw(s);
        }
        // Windows' left click (D8).
        TrayEvent::Activate { .. } => s.open_window(),
        TrayEvent::HostChanged(shown) => host_changed(s, shown),
        TrayEvent::ThemeChanged(dark) => s.tray.dark = dark,
        _ => {}
    }
}

/// A tray host started or stopped showing the icon. When one that showed it goes away with no
/// window open, the window opens, so the app never runs unseen; Linux's first word that no host
/// shows it opens nothing, so a background launch stays in the background.
fn host_changed(s: &mut State, shown: bool) {
    let Shown::On { hosted, .. } = &mut s.tray.shown else {
        return;
    };
    let gone = std::mem::replace(hosted, shown) && !shown;
    if gone && s.window.is_none() {
        s.open_window();
    }
}

/// Rune's tray. Linux hosts don't tint the glyph, so the desktop's color scheme comes as the
/// tray's theme too, from the XDG appearance portal, where 1 is dark; elsewhere nothing follows.
pub(crate) fn system_tray(spec: TraySpec, events: Events) -> Result<Box<dyn Icon>, TrayError> {
    let events: Arc<dyn Fn(TrayEvent) + Send + Sync> = Arc::from(events);
    let scheme = Arc::clone(&events);
    let appearance =
        rune::desktop_setting("org.freedesktop.appearance", "color-scheme", move |value| {
            scheme(TrayEvent::ThemeChanged(value.as_i64() == Some(1)))
        });
    let tray = Tray::new(spec, move |event| events(event))?;
    Ok(Box::new(SystemTray {
        tray,
        _appearance: appearance,
    }))
}

struct SystemTray {
    tray: Tray,
    _appearance: DesktopSettingWatch,
}

impl Icon for SystemTray {
    fn set_menu(&self, menu: Vec<TrayItem>) {
        self.tray.set_menu(menu);
    }

    fn set_icon(&self, icon: TrayIcon) -> Result<(), TrayError> {
        self.tray.set_icon(icon)
    }

    fn host_shown(&self) -> Option<bool> {
        self.tray.host_shown()
    }
}

#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod tests;
