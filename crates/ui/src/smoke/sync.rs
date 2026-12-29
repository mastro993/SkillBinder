//! Sync: without a remote, the setup column takes a URL of Unicode text and offers Connect; with
//! one, the status card reads its state, and its ⋯ menu opens and, on Escape, gives the focus
//! back; without Git, it offers a way to get it.

use super::driver::{Driver, ensure};
use rune::Key;

const URL: &str = "sync-remote-url";
const TYPED: &str = "café 日本語";
const MENU: &str = "sync-more";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    let (git, connected) = driver.read(|s| {
        let git = s.snapshot.bootstrap.git_version.is_some();
        (git, s.snapshot.sync.remote.is_some())
    })?;
    match (git, connected) {
        (false, _) => needs_git(driver),
        (true, false) => setup(driver),
        (true, true) => status(driver),
    }
}

fn needs_git(driver: &Driver) -> Result<(), String> {
    driver.expect("Sync offers a way to get Git", |_, frame| {
        let offered = frame.shows("git-install") || frame.shows("git-download");
        ensure(offered, "no button gets Git")?;
        ensure(frame.shows("sync-check-git"), "Check again is missing")
    })
}

fn setup(driver: &Driver) -> Result<(), String> {
    driver.expect("Sync offers to connect a remote", |_, frame| {
        ensure(frame.shows("sync-connect"), "Connect is not on screen")?;
        let main = frame.shows_text_in("sync-remote-branch", "main");
        ensure(main, "the branch does not start as main")
    })?;
    driver.focus(URL)?;
    driver.key(Key::Text(TYPED.to_owned()));
    driver.expect("the URL takes Unicode text", |_, frame| {
        ensure(frame.shows_text_in(URL, TYPED), "it does not show the text")
    })?;
    for _ in TYPED.chars() {
        driver.key(Key::Backspace);
    }
    driver.expect("the URL is empty again", |_, frame| {
        ensure(!frame.shows_text_in(URL, "café"), "the text is still there")
    })
}

fn status(driver: &Driver) -> Result<(), String> {
    driver.expect("Sync shows its state", |_, frame| {
        let title = frame.text_of("sync-title");
        ensure(title.is_some_and(|title| !title.is_empty()), "it has none")
    })?;
    driver.press(MENU)?;
    driver.expect("the menu opens", |_, frame| {
        ensure(frame.shows("sync-disconnect"), "Disconnect is not in it")
    })?;
    driver.key(Key::Escape);
    driver.expect("Escape closes the menu", |_, frame| {
        ensure(!frame.shows("sync-disconnect"), "it is still open")?;
        ensure(frame.focus_within(MENU), "the focus did not come back")
    })
}
