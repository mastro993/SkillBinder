//! Explore: it shows the catalog, or that it could not be loaded, over Your repositories; a
//! skill's card opens its detail dialog, which gives the focus back on Escape; a search that
//! matches nothing says so and Clear search brings the sections back; and Add repository opens on
//! its field. It installs and adds nothing.

use super::driver::{Driver, Frame, ensure};
use crate::pages::explore::first_card;
use crate::state::State;
use rune::Key;
use skillbinder_proto::CatalogState;

const SEARCH: &str = "explore-search";
/// What the steps type: accents and CJK, which need font fallback.
const TYPED: &str = "Smoke café 日本語";
/// Kit's keys for the dialogs' panels.
const DETAIL: &str = "skill-detail-dialog";
const ADD: &str = "add-repository-dialog";
const TRENDING: &str = "explore-trending";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    driver.expect("Explore shows the catalog or why it can't", |s, frame| {
        ensure(
            frame.shows("explore-repositories"),
            "Your repositories is not on screen",
        )?;
        let loading = s.snapshot.explore.state == CatalogState::Loading;
        ensure(!loading, "the catalog is still loading")?;
        let shown = match s.snapshot.explore.catalog {
            Some(_) => frame.shows(TRENDING),
            None => frame.shows("explore-unreachable") || frame.shows("explore-catalog-line"),
        };
        ensure(shown, "neither Trending nor why it is missing is on screen")
    })?;
    if let Some(card) = driver.read(card)? {
        detail(driver, card)?;
    }
    search(driver)?;
    add_repository(driver)
}

/// The first Trending card, which a world with no catalog lacks.
fn card(s: &State) -> Option<String> {
    first_card(&s.snapshot)
}

fn detail(driver: &Driver, card: String) -> Result<(), String> {
    driver.press(&card)?;
    driver.expect("Space opens the skill's detail dialog", |_, frame| {
        ensure(frame.shows(DETAIL), "the dialog is not on screen")?;
        ensure(frame.focus_within(DETAIL), "focus stayed outside it")?;
        ensure(frame.shows("explore-detail-about"), "it has no About card")
    })?;
    driver.key(Key::Escape);
    driver.expect("Escape closes it and returns focus", move |_, frame| {
        ensure(!frame.shows(DETAIL), "the dialog is still on screen")?;
        ensure(
            frame.focus_within(&card),
            "focus did not return to the card",
        )
    })
}

fn search(driver: &Driver) -> Result<(), String> {
    driver.focus(SEARCH)?;
    driver.key(Key::Text(TYPED.to_owned()));
    driver.expect(
        "the search shows Unicode text and finds nothing",
        |_, frame| {
            ensure(
                frame.shows_text_in(SEARCH, TYPED),
                "the field does not show the typed text",
            )?;
            ensure(
                frame.shows("explore-no-match"),
                "it does not say that no skill matches",
            )
        },
    )?;
    driver.press("explore-clear-search")?;
    driver.expect("Clear search brings the sections back", |_, frame| {
        ensure(frame.shows("explore-sections"), "the sections are not back")
    })
}

fn add_repository(driver: &Driver) -> Result<(), String> {
    use crate::pages::explore::{ADD as MORE, ADD_FIRST};
    let any = driver.read(|s| !s.snapshot.explore.repositories.is_empty())?;
    let add = match any {
        true => MORE,
        false => ADD_FIRST,
    };
    driver.press(add)?;
    driver.expect("Add repository opens", |s, frame| {
        ensure(frame.shows(ADD), "the dialog is not on screen")?;
        // Without Git its field takes nothing.
        let field = s.snapshot.bootstrap.git_version.is_some();
        ensure(focused(frame, field), "focus is not in the dialog's field")
    })?;
    driver.key(Key::Escape);
    driver.expect("Escape closes it and returns focus", move |_, frame| {
        ensure(!frame.shows(ADD), "the dialog is still on screen")?;
        ensure(
            frame.focus_within(add),
            "focus did not return to its button",
        )
    })
}

fn focused(frame: &Frame, field: bool) -> bool {
    frame.focus_within(match field {
        true => "add-repository-url",
        false => ADD,
    })
}
