//! Library on the seeded world: a row's place popover opens from the keyboard, keeps Tab inside,
//! and gives focus back on Escape; a folder's tab says the folder is empty; the search narrows
//! the list with Unicode text; the Delete folder dialog refuses Return; and Scan for skills opens
//! the Import skills dialog.

use super::FOLDER;
use super::driver::{Driver, ensure};
use crate::dialogs::DialogState;
use crate::pages::library::{ask_delete, tab_key};
use crate::place_popover::trigger_key;
use crate::state::State;
use rune::Key;
use skillbinder_proto::{FolderId, SkillId, WorkspaceId};

/// What the steps type: accents and CJK, which need font fallback.
const TYPED: &str = "Smoke café 日本語";
/// Kit's key for the dialog's panel.
const DIALOG: &str = "delete-folder-dialog";
const POPOVER: &str = "place-popover";
const SEARCH: &str = "skill-list-search";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    popover(driver)?;
    folder_tab(driver)?;
    search_and_delete(driver)?;
    super::import::steps(driver)
}

/// The first row's place popover: Space opens it on your agents and each workspace, Tab stays
/// inside, and Escape closes it with focus back on its trigger. A world with no library skill
/// yet, such as a development world the run onboards, has no row to open it from.
fn popover(driver: &Driver) -> Result<(), String> {
    let Some((skill, workspaces)) = driver.read(placed)? else {
        return Ok(());
    };
    let trigger = trigger_key(&skill);
    driver.press(&trigger)?;
    let blocks: Vec<String> = workspaces
        .iter()
        .map(|id| format!("place-ws-{id}"))
        .collect();
    driver.expect(
        "Space opens the popover on your agents and the workspace",
        move |_, frame| {
            ensure(frame.shows(POPOVER), "the popover is not on screen")?;
            let agents = frame.shows("place-agents-universal") || !frame.shows("no-agents");
            ensure(agents, "it lists no agent")?;
            let all = blocks.iter().all(|block| frame.shows(block));
            ensure(all, "it has no block for a workspace")
        },
    )?;
    driver.key(Key::Tab);
    driver.expect("Tab stays inside the popover", |_, frame| {
        ensure(frame.focus_within(POPOVER), "focus left the popover")
    })?;
    driver.key(Key::Escape);
    driver.expect(
        "Escape closes the popover and returns focus",
        move |_, frame| {
            ensure(!frame.shows(POPOVER), "the popover is still on screen")?;
            ensure(
                frame.focus_within(&trigger),
                "focus did not return to the trigger",
            )
        },
    )
}

/// The empty folder's tab, chosen from the keyboard, says it holds no skill; All skills follows.
fn folder_tab(driver: &Driver) -> Result<(), String> {
    let Some((id, _)) = driver.read(folder)? else {
        return Err(format!("the world has no {FOLDER} folder"));
    };
    driver.press(&tab_key(Some(&id)))?;
    let empty = format!("No skills in {FOLDER}");
    let note = empty.clone();
    driver.expect("the folder's tab shows it is empty", move |_, frame| {
        ensure(
            frame.text_of("library-empty-title") == Some(note.as_str()),
            "it shows something else",
        )
    })?;
    driver.press(&tab_key(None))?;
    driver.expect("All skills leaves the folder", move |_, frame| {
        ensure(
            frame.text_of("library-empty-title") != Some(empty.as_str()),
            "it still shows the folder",
        )
    })
}

fn search_and_delete(driver: &Driver) -> Result<(), String> {
    driver.focus(SEARCH)?;
    driver.key(Key::Text(TYPED.to_owned()));
    driver.expect("the search shows Unicode text and narrows", |s, frame| {
        ensure(
            search(s) == Some(TYPED),
            "the field did not take the typed text",
        )?;
        ensure(
            frame.shows_text_in(SEARCH, TYPED),
            "the field does not show it",
        )?;
        let narrowed = frame.shows_text_in("library", "No skills match");
        ensure(narrowed, "the list did not narrow")
    })?;
    let Some((id, revision)) = driver.read(folder)? else {
        return Err(format!("the world has no {FOLDER} folder"));
    };
    let tab = tab_key(Some(&id));
    driver.focus(&tab)?;
    driver.act(move |s, _| ask_delete(s, id, revision));
    driver.expect("the dialog takes focus", |_, frame| {
        ensure(frame.shows(DIALOG), "the dialog is not on screen")?;
        ensure(frame.focus_within(DIALOG), "focus stayed outside it")
    })?;
    driver.key(Key::Enter);
    driver.keep("the dialog refuses Return", |s, frame| {
        ensure(!deleting(s), "Return started the delete")?;
        ensure(asking(s), "Return closed the dialog")?;
        ensure(frame.focus_within(DIALOG), "focus left the dialog")
    })?;
    driver.key(Key::Escape);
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

fn search(s: &State) -> Option<&str> {
    let window = s.window.as_ref()?;
    Some(window.pages.list.search.text.as_str())
}

/// The first library skill and every workspace.
fn placed(s: &State) -> Option<(SkillId, Vec<WorkspaceId>)> {
    let library = s.snapshot.library.as_ref()?;
    let skill = library.library.skills.first()?.id.clone();
    let workspaces = s
        .snapshot
        .workspaces
        .iter()
        .map(|workspace| workspace.id.clone());
    Some((skill, workspaces.collect()))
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
