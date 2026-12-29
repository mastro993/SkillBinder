//! A place's page: it names its place, Clear filters drops the search Library left typed, its
//! first skill is listed, and Add skill opens the picker and takes the focus back. On a
//! workspace's page a library skill it lacks is also added through the picker and deleted, Undo
//! restores it, and deleting it again leaves the world as it was.

use super::driver::{Driver, Frame, ensure};
use crate::place::{Place, Resolved};
use crate::presets::active_preset;
use crate::skill_list::item;
use crate::state::{Route, State};
use rune::Key;
use skillbinder_proto::{LibraryView, SkillId};

const ADD: &str = "add-skill";
const PICKER: &str = "skill-picker-dialog";
const CLEAR: &str = "skill-list-clear-filters";
/// What a page with no library skill shows: its found skills, or that nothing is there.
const NO_SKILL: [&str; 4] = ["skill-list", "skill-grid", "workspace-empty", "agent-empty"];
/// Kit's key for the toast's buttons, of which Undo is the only one.
const UNDO: &str = "actions";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    let Some(name) = driver.read(name)? else {
        return Err("the window shows no place's page".to_owned());
    };
    driver.expect("the page names its place", move |_, frame| {
        ensure(
            frame.text_of("page-name") == Some(name.as_str()),
            "its header says something else",
        )
    })?;
    if driver.read(searching)? {
        driver.expect("the search Library left narrows the page", |_, frame| {
            ensure(frame.shows(CLEAR), "it does not say No skills match")
        })?;
        driver.press(CLEAR)?;
    }
    driver.expect("the page lists its first skill", |s, frame| {
        ensure(!searching(s), "the search is still there")?;
        let first = on_here(s).and_then(|skills| skills.first().copied());
        match first {
            Some(skill) => ensure(lists(frame, skill), "the skill has no row"),
            None => ensure(
                NO_SKILL.iter().any(|key| frame.shows(key)),
                "it shows neither a list nor that nothing is on",
            ),
        }
    })?;
    open_picker(driver)?;
    driver.key(Key::Escape);
    driver.expect("Escape closes the picker and returns focus", |_, frame| {
        ensure(!frame.shows(PICKER), "the picker is still on screen")?;
        ensure(frame.focus_within(ADD), "focus did not return to Add skill")
    })
}

pub(super) fn workspace(driver: &Driver) -> Result<(), String> {
    steps(driver)?;
    // A world the run onboards has no library skill yet.
    let Some(skill) = driver.read(absent)? else {
        return Ok(());
    };
    open_picker(driver)?;
    driver.press(&format!("picker-check-{skill}"))?;
    let card = format!("picker-selected-{skill}");
    driver.expect("Space picks the skill", move |_, frame| {
        ensure(frame.shows(&card), "it has no card under Selected")
    })?;
    driver.press("picker-add")?;
    settled(driver, &skill, "Added", true)?;
    let delete = format!("place-remove-{skill}");
    driver.press(&delete)?;
    settled(driver, &skill, "Removed", false)?;
    driver.press(UNDO)?;
    let restored = skill.clone();
    // A scan can bring the row back before Undo returns, and the page refuses Delete until then.
    driver.expect("Undo restores the deleted skill", move |s, frame| {
        ensure(lists(frame, &restored), "its row is not back")?;
        ensure(!frame.shows("toast-message"), "the toast is still up")?;
        ensure(!s.gate.blocked(&s.snapshot), "it still runs")
    })?;
    driver.press(&delete)?;
    settled(driver, &skill, "Removed", false)
}

fn open_picker(driver: &Driver) -> Result<(), String> {
    driver.press(ADD)?;
    driver.expect("Add skill opens the picker on its search", |_, frame| {
        ensure(frame.shows(PICKER), "the picker is not on screen")?;
        ensure(
            frame.focus_within("picker-search"),
            "focus is not in its search",
        )
    })
}

/// Waits until the toast says `done` of `skill`, whose row then is `listed` or gone.
fn settled(driver: &Driver, skill: &SkillId, done: &str, listed: bool) -> Result<(), String> {
    let (toast, skill) = (format!("{done} {skill}"), skill.clone());
    driver.expect(&format!("the toast says {toast}"), move |_, frame| {
        ensure(
            frame.text_of("toast-message") == Some(toast.as_str()),
            "the toast is not on screen",
        )?;
        ensure(
            lists(frame, &skill) == listed,
            "the list does not show the change",
        )
    })
}

/// The place whose page the window shows.
fn place(s: &State) -> Option<Place> {
    match s.window.as_ref()?.nav.route() {
        Route::Workspace(id) => Some(Place::Workspace(id.clone())),
        Route::Agent(id) => Some(Place::Agent(id.clone())),
        Route::Universal => Some(Place::Universal),
        _ => None,
    }
}

fn name(s: &State) -> Option<String> {
    let place = place(s)?;
    let resolved = Resolved::of(&s.snapshot, &place)?;
    Some(resolved.name().to_owned())
}

fn searching(s: &State) -> bool {
    let window = s.window.as_ref();
    window.is_some_and(|window| !window.pages.list.query().is_empty())
}

/// The ids of the library skills on in the shown place.
fn on_here(s: &State) -> Option<Vec<&SkillId>> {
    let place = place(s)?;
    let active = active_preset(&s.snapshot).map(|preset| &preset.id);
    let skills = Resolved::of(&s.snapshot, &place)?.skills(&s.snapshot, active);
    Some(skills.into_iter().map(|skill| &skill.id).collect())
}

/// The first library skill the shown place lacks.
fn absent(s: &State) -> Option<SkillId> {
    let here = on_here(s)?;
    let library = &s.snapshot.library.as_ref()?.library;
    let mut ids = library.skills.iter().map(|skill| &skill.id);
    ids.find(|id| !here.contains(id)).cloned()
}

/// Whether `skill` has its row or tile.
fn lists(frame: &Frame, skill: &SkillId) -> bool {
    let layouts = [LibraryView::List, LibraryView::Grid];
    layouts
        .iter()
        .any(|layout| frame.shows(&item::key(*layout, skill)))
}
