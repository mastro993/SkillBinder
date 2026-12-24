//! The sidebar's toggle, Back, and Forward: at the end of the band over the sidebar while it
//! shows, and at the start of the page's header while it is hidden, where the toggle stays at
//! the same place past the traffic lights. ⌘B and View > Toggle Sidebar toggle it too, and wait
//! while the progress strip, or a dialog whose operation runs, holds the window. Back and Forward
//! wait for any open dialog to close.

use crate::dialogs::DialogState;
use crate::preferences;
use crate::state::{Nav, State, WindowState};
use rune::{Cx, El, Tx, el, row};
use rune_kit::{IconButton, IconButtonVariant, Kit};
use skillbinder_design::HEADER_HEIGHT;
use skillbinder_design::icons::{ARROW_LEFT, ARROW_RIGHT, PANEL_LEFT_CLOSE, PANEL_LEFT_OPEN};
use skillbinder_design::sidebar::INSET;
use skillbinder_design::tokens::space;

const TOGGLE: &str = "sidebar-toggle-button";

/// The band over the sidebar, which moves the window: the toggle past the traffic lights, then
/// Back and Forward at its end.
pub(super) fn band(s: &State, window: &WindowState, k: &Kit, cx: &Cx<State>) -> El {
    row()
        .key("sidebar-band")
        .w_full()
        .h(HEADER_HEIGHT)
        .pl(lead(cx))
        .pr(INSET)
        .gap(space::XS)
        .items_center()
        .window_drag()
        .child(toggle_button(s, window, k))
        .child(el().grow(1.0))
        .children(history(window, k))
}

/// While the sidebar is hidden, what starts the page's header: the toggle where the band had it,
/// then Back and Forward, and the room they take from the header's start.
pub(crate) fn page_controls(s: &State, k: &Kit, cx: &Cx<State>) -> Option<(El, f32)> {
    let window = s.window.as_ref()?;
    if s.sidebar.pane.is_open() {
        return None;
    }
    let controls = row()
        .key("page-controls")
        .gap(space::XS)
        .items_center()
        .child(toggle_button(s, window, k))
        .children(history(window, k));
    Some((controls, lead(cx)))
}

/// Where the toggle starts: past the traffic lights, or in from the window's edge without them.
fn lead(cx: &Cx<State>) -> f32 {
    match cx.titlebar_inset() {
        inset if inset > 0.0 => inset + space::XL,
        _ => space::MD,
    }
}

fn toggle_button(s: &State, window: &WindowState, k: &Kit) -> El {
    let (glyph, label) = match s.sidebar.pane.is_open() {
        true => (&PANEL_LEFT_CLOSE, "Hide sidebar"),
        false => (&PANEL_LEFT_OPEN, "Show sidebar"),
    };
    IconButton::new(glyph)
        .variant(IconButtonVariant::GhostMuted)
        .label(label)
        .help(label)
        .aria_disabled(held(window))
        .on_press(press_toggle)
        .build(k)
        .key(TOGGLE)
}

/// The toggle pressed: as ⌘B, and the keyboard's focus follows it to the toggle that shows.
fn press_toggle(s: &mut State, tx: &mut Tx) {
    toggle(s, tx);
    if tx.focus_visible() {
        let shown = match s.sidebar.pane.is_open() {
            true => "sidebar-band",
            false => "page-controls",
        };
        tx.focus_in(shown, TOGGLE, true);
    }
}

fn history(window: &WindowState, k: &Kit) -> [El; 2] {
    let button = |glyph, label: &str, inactive: bool| {
        IconButton::new(glyph)
            .variant(IconButtonVariant::GhostMuted)
            .label(label)
            .help(label)
            .aria_disabled(inactive)
    };
    let back = button(&ARROW_LEFT, "Back", !window.nav.can_go_back());
    let forward = button(&ARROW_RIGHT, "Forward", !window.nav.can_go_forward());
    [
        back.on_press(go_back).build(k).key("go-back"),
        forward.on_press(go_forward).build(k).key("go-forward"),
    ]
}

/// Whether the window waits: the progress strip shows, or a dialog's operation runs.
fn held(window: &WindowState) -> bool {
    window.strip.is_some() || window.dialog.holds()
}

/// Hides the sidebar, or shows it, unless the window waits, and saves the choice.
pub(crate) fn toggle(s: &mut State, tx: &mut Tx) {
    if s.window.as_ref().is_none_or(held) {
        return;
    }
    s.sidebar.pane.toggle();
    // A menu's shortcut is no input in the window, so the sidebar asks for its motion.
    tx.animated();
    let collapsed = !s.sidebar.pane.is_open();
    preferences::save(
        s,
        |preferences| preferences.sidebar_collapsed = collapsed,
        |_| {},
    );
}

pub(crate) fn go_back(s: &mut State, tx: &mut Tx) {
    walk(s, tx, Nav::back);
}

pub(crate) fn go_forward(s: &mut State, tx: &mut Tx) {
    walk(s, tx, Nav::forward);
}

/// Moves through the history as `step` says, unless a dialog is open.
fn walk(s: &mut State, tx: &mut Tx, step: fn(&mut Nav) -> bool) {
    let window = s.window.as_ref();
    if window.is_some_and(|window| matches!(window.dialog, DialogState::None)) {
        s.navigate(step);
        tx.animated();
    }
}
