//! Light or dark: the preference Settings' Theme and the sidebar's toggle set, which the window's
//! kit and, through Rune, the window's own chrome follow at once.

use crate::preferences;
use crate::state::State;
use rune::{ColorScheme, El};
use rune_kit::{IconButton, IconButtonVariant, Kit};
use skillbinder_design::icons::{MOON, SUN};
use skillbinder_proto::Appearance;

/// Whether the window draws dark, where `system` says whether the system does.
pub(crate) fn dark(s: &State, system: bool) -> bool {
    match preferences::chosen(s).appearance {
        Appearance::System => system,
        Appearance::Light => false,
        Appearance::Dark => true,
    }
}

/// Follows the preference in the window's own chrome: its buttons, its panels, and its menus.
pub(crate) fn follow(s: &mut State) {
    let scheme = match preferences::chosen(s).appearance {
        Appearance::System => ColorScheme::System,
        Appearance::Light => ColorScheme::Light,
        Appearance::Dark => ColorScheme::Dark,
    };
    if std::mem::replace(&mut s.scheme, scheme) != scheme {
        s.svc.app.set_color_scheme(scheme);
    }
}

pub(crate) fn choose(s: &mut State, appearance: Appearance) {
    preferences::save(s, |saved| saved.appearance = appearance, |_| {});
}

/// The button that switches light and dark, showing the glyph of the mode the window is in.
pub(crate) fn toggle(system: bool, k: &Kit) -> El {
    let (glyph, label) = match k.dark {
        true => (&MOON, "Switch to light theme"),
        false => (&SUN, "Switch to dark theme"),
    };
    IconButton::new(glyph)
        .variant(IconButtonVariant::GhostMuted)
        .label(label)
        .help(label)
        .on_press(move |s: &mut State| {
            let appearance = preferences::chosen(s).appearance.toggled(system);
            choose(s, appearance);
        })
        .build(k)
        .key("sidebar-appearance")
}
