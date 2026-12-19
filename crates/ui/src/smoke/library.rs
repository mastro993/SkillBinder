//! Library's smoke steps: Unicode typed into the search, which narrows the list; then the Smoke
//! folder's Delete dialog, which takes focus, refuses Return, and on Escape closes and gives focus
//! back to the folder's tab. The world has no skills and one folder named Smoke.

use super::driver::{Driver, ensure};
use crate::pages::library::{ask_delete, tab_key};
use crate::state::State;
use rune::{Key, KeyEvent, Mods};
use skillbinder_proto::FolderId;

/// What the steps type: accents and CJK, which need font fallback.
const TYPED: &str = "Smoke café 日本語";
/// Kit's key for the dialog's panel.
const DIALOG: &str = "delete-folder-dialog";
/// The folder the world was given for the dialog.
const FOLDER: &str = "Smoke";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    driver.act(|_, tx| tx.focus("library-search", false));
    driver.expect("the search takes focus", |_, frame| {
        ensure(frame.focus_within("library-search"), "focus is elsewhere")
    })?;
    driver.act(|_, tx| tx.send_key(press(Key::Text(TYPED.to_owned()))));
    driver.expect("the search shows Unicode text and narrows", |s, frame| {
        ensure(
            search(s) == Some(TYPED),
            "the field did not take the typed text",
        )?;
        ensure(
            frame.shows_text_in("library-search", TYPED),
            "the field does not show it",
        )?;
        let narrowed = frame.shows_text_in("library", "No skills match the search.");
        ensure(narrowed, "the list did not narrow")
    })?;
    let Some((id, revision)) = driver.read(folder)? else {
        return Err(format!("the world has no {FOLDER} folder"));
    };
    let tab = tab_key(Some(&id));
    let focus = tab.clone();
    driver.act(move |_, tx| tx.focus(focus, false));
    let expected = tab.clone();
    driver.expect("the folder's tab takes focus", move |_, frame| {
        ensure(frame.focus_within(&expected), "focus is elsewhere")
    })?;
    driver.act(move |s, _| ask_delete(s, id, revision));
    driver.expect("the dialog takes focus", |_, frame| {
        ensure(frame.shows(DIALOG), "the dialog is not on screen")?;
        ensure(frame.focus_within(DIALOG), "focus stayed outside it")
    })?;
    driver.act(|_, tx| tx.send_key(press(Key::Enter)));
    driver.expect("the dialog refuses Return", |s, frame| {
        ensure(frame.shows(DIALOG), "Return closed the dialog")?;
        ensure(!deleting(s), "Return started the delete")
    })?;
    driver.act(|_, tx| tx.send_key(press(Key::Escape)));
    driver.expect(
        "Escape closes the dialog and returns focus",
        move |s, frame| {
            ensure(!frame.shows(DIALOG), "the dialog is still on screen")?;
            ensure(!deleting(s), "the delete started")?;
            ensure(
                frame.focus_within(&tab),
                "focus did not return to the folder's tab",
            )
        },
    )
}

fn press(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::NONE,
    }
}

/// What Library's search holds.
fn search(s: &State) -> Option<&str> {
    let window = s.window.as_ref()?;
    Some(window.pages.library.search.text.as_str())
}

/// The Smoke folder, and the library revision it is in.
fn folder(s: &State) -> Option<(FolderId, String)> {
    let library = s.snapshot.library.as_ref()?;
    let folders = &library.library.folders;
    let folder = folders.iter().find(|folder| folder.name == FOLDER)?;
    Some((folder.id.clone(), library.revision.clone()))
}

/// Whether a delete runs: the dialog's confirm takes the window's gate as it starts one.
fn deleting(s: &State) -> bool {
    s.gate.busy
}
