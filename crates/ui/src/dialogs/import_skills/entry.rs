//! The ways into the dialog (design L1 to L4): Scan for skills in Library's header, with a quiet
//! count of the found skills not in library, and the empty library's Scan for skills.

use super::open;
use crate::pages::import::list::found_count;
use crate::state::State;
use rune::{El, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit};
use skillbinder_design::icons::FOLDER_SEARCH;

/// Scan for skills: a ghost button with the folder-search glyph and, when any are found, the
/// muted count of found skills not in library. It is unavailable while a change blocks the
/// window.
pub(crate) fn scan_button(s: &State, k: &Kit) -> El {
    let found = found_count(&s.snapshot);
    let blocked = s.gate.blocked(&s.snapshot);
    let label = format!("Scan for skills, {found} not in library");
    let scan = |s: &mut State| open(s, "library-scan", None);
    let button = match found {
        0 => IconButton::new(&FOLDER_SEARCH)
            .variant(IconButtonVariant::Ghost)
            .label(label)
            .help("Scan for skills")
            .aria_disabled(blocked)
            .on_press(scan)
            .build(k),
        found => {
            let muted = k.c.text_muted;
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .icon(&FOLDER_SEARCH)
                .label_with(move |font, _| text(found.to_string()).font(font).color(muted))
                .help("Scan for skills")
                .aria_disabled(blocked)
                .on_press(scan)
                .build(k)
        }
    };
    button.key("library-scan")
}

/// The empty library's primary Scan for skills. Nothing opens by itself.
pub(crate) fn scan_action(s: &State, k: &Kit) -> El {
    Button::new("Scan for skills")
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::Small)
        .aria_disabled(s.gate.blocked(&s.snapshot))
        .on_press(|s: &mut State| open(s, "library-empty-scan", None))
        .build(k)
        .key("library-empty-scan")
}
