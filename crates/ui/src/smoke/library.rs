use super::FOLDER;
use super::driver::{Driver, ensure};
use crate::dialogs::DialogState;
use crate::pages::library::{ask_delete, tab_key};
use crate::state::State;
use rune::{Key, KeyEvent, Mods};
use skillbinder_proto::FolderId;

/// What the steps type: accents and CJK, which need font fallback.
const TYPED: &str = "Smoke café 日本語";
/// Kit's key for the dialog's panel.
const DIALOG: &str = "delete-folder-dialog";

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
    driver.keep("the dialog refuses Return", |s, frame| {
        ensure(!deleting(s), "Return started the delete")?;
        ensure(asking(s), "Return closed the dialog")?;
        ensure(frame.focus_within(DIALOG), "focus left the dialog")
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

fn search(s: &State) -> Option<&str> {
    let window = s.window.as_ref()?;
    Some(window.pages.library.search.text.as_str())
}

fn folder(s: &State) -> Option<(FolderId, String)> {
    let library = s.snapshot.library.as_ref()?;
    let folders = &library.library.folders;
    let folder = folders.iter().find(|folder| folder.name == FOLDER)?;
    Some((folder.id.clone(), library.revision.clone()))
}

fn asking(s: &State) -> bool {
    let dialog = s.window.as_ref().map(|window| &window.dialog);
    matches!(dialog, Some(DialogState::DeleteFolder(_)))
}

fn deleting(s: &State) -> bool {
    s.gate.attempt.is_some()
}
