//! Settings: it opens on every section, the search narrows it to the menu bar switch, which turns
//! the icon off and on again from the keyboard, and the Updates tab shows the running version and
//! its status.

use super::driver::{Driver, ensure};
use rune::Key;

const SEARCH: &str = "settings-search";
const TYPED: &str = "menu";
const SWITCH: &str = "settings-tray";
const SECTIONS: [&str; 5] = [
    "settings-general",
    "settings-agents",
    "settings-library",
    "settings-updates",
    "settings-troubleshooting",
];

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    driver.expect("Settings opens on every section", |_, frame| {
        let mut sections = SECTIONS.into_iter();
        match sections.find(|section| !frame.shows(section)) {
            Some(missing) => Err(format!("{missing} is not on screen")),
            None => Ok(()),
        }
    })?;
    driver.focus(SEARCH)?;
    driver.key(Key::Text(TYPED.to_owned()));
    driver.expect("the search keeps the menu bar switch", |_, frame| {
        ensure(frame.shows(SWITCH), "the switch is not on screen")?;
        let theme = frame.shows("settings-theme-row");
        ensure(!theme, "a row that doesn't match is still there")?;
        ensure(!frame.shows("settings-updates"), "so is a section")
    })?;
    let on = driver.read(|s| s.snapshot.preferences.show_in_tray)?;
    for shown in [!on, on] {
        driver.press(SWITCH)?;
        driver.expect("the switch saves", move |s, _| {
            let saved = s.snapshot.preferences.show_in_tray;
            ensure(saved == shown, "the preference did not change")?;
            // A system with no tray refuses the icon, so only its coming down is certain.
            ensure(shown || !s.tray.shows(), "the icon is still up")
        })?;
    }
    driver.focus(SEARCH)?;
    for _ in TYPED.chars() {
        driver.key(Key::Backspace);
    }
    driver.expect(
        "clearing the search brings every section back",
        |_, frame| ensure(frame.shows("settings-updates"), "Updates is still hidden"),
    )?;
    driver.press("settings-updates-tab")?;
    driver.expect("Updates shows the version and its status", |s, frame| {
        ensure(!frame.shows("settings-general"), "All is still chosen")?;
        let running = s.snapshot.app_update.current.to_string();
        ensure(
            frame.text_of("settings-version") == Some(running.as_str()),
            "the version is not on screen",
        )?;
        let status = frame.text_of("settings-update-status");
        ensure(
            status.is_some_and(|line| !line.is_empty()),
            "it has no status",
        )
    })
}
