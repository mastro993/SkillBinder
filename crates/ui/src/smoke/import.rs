//! The Import skills dialog on the world: Scan for skills, pressed from the keyboard, opens it
//! with the focus inside; its scan ends in the list, or in "No new skills found." on a world
//! whose found skills are all in library; and Escape closes it, importing nothing, with the
//! focus back on Scan for skills.

use super::driver::{Driver, ensure};
use crate::dialogs::DialogState;
use crate::state::State;
use rune::{Key, KeyEvent, Mods};

/// Kit's key for the dialog's panel.
const DIALOG: &str = "import-skills-dialog";
const SCAN: &str = "library-scan";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    driver.act(|_, tx| tx.focus(SCAN, true));
    driver.expect("Scan for skills takes focus", |_, frame| {
        ensure(frame.focus_within(SCAN), "focus is elsewhere")
    })?;
    driver.act(|_, tx| tx.send_key(press(Key::Text(" ".to_owned()))));
    driver.expect(
        "Space opens the dialog with the focus inside",
        |s, frame| {
            ensure(open(s), "the dialog did not open")?;
            ensure(frame.shows(DIALOG), "the dialog is not on screen")?;
            ensure(frame.focus_within(DIALOG), "focus stayed outside it")
        },
    )?;
    driver.expect("the scan ends in the list or in nothing new", |_, frame| {
        let nothing = frame.text_of("import-empty") == Some("No new skills found.");
        ensure(
            nothing || frame.shows("import-list"),
            "it is still scanning",
        )
    })?;
    driver.act(|_, tx| tx.send_key(press(Key::Escape)));
    driver.expect("Escape closes the dialog and returns focus", |s, frame| {
        ensure(!frame.shows(DIALOG), "the dialog is still on screen")?;
        ensure(s.gate.change.is_none(), "an import started")?;
        ensure(frame.focus_within(SCAN), "focus did not return to Scan")
    })
}

fn press(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::NONE,
    }
}

fn open(s: &State) -> bool {
    let dialog = s.window.as_ref().map(|window| &window.dialog);
    matches!(dialog, Some(DialogState::ImportSkills(_)))
}
