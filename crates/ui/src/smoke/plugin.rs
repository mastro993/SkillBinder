//! A plugin's page and a plugin skill's page: the plugin page shows its agents, and its first
//! skill opens that skill's page, read from the plugin; the Plugins crumb leads back to Library's
//! Plugins tab.

use super::driver::{Driver, ensure};
use crate::state::{Route, State};
use rune::Key;

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    driver.expect("the plugin's page lists its agents", |_, frame| {
        ensure(frame.shows("plugin-page"), "the page is not on screen")?;
        ensure(
            frame.shows("plugin-agents"),
            "its Agents card is not on screen",
        )
    })?;
    let Some(slug) = driver.read(first_skill)? else {
        // A plugin without skills has no skill page to open.
        return back(driver);
    };
    driver.press(&format!("plugin-skill-{slug}"))?;
    driver.expect("the skill opens its page", |s, _| {
        ensure(shown_skill(s).is_some(), "the plugin's page is still open")
    })?;
    skill(driver)
}

/// A plugin skill's page names the skill and its plugin.
pub(super) fn skill(driver: &Driver) -> Result<(), String> {
    let Some(slug) = driver.read(shown_skill)? else {
        return Err("the window shows no plugin skill's page".to_owned());
    };
    driver.expect("the skill's page reads from the plugin", move |_, frame| {
        ensure(
            frame.shows("plugin-skill-from"),
            "From plugin is not on screen",
        )?;
        ensure(
            frame.text_of("plugin-skill-name") == Some(slug.as_str()),
            "the page lacks the skill's slug",
        )
    })?;
    back(driver)
}

fn back(driver: &Driver) -> Result<(), String> {
    driver.focus("crumb-plugins")?;
    driver.key(Key::Enter);
    driver.expect("Plugins leads back to Library's Plugins tab", |_, frame| {
        ensure(
            frame.shows("plugins-content"),
            "the Plugins tab is not on screen",
        )
    })
}

fn first_skill(s: &State) -> Option<String> {
    let Route::Plugin(id) = s.window.as_ref()?.nav.route() else {
        return None;
    };
    let plugin = s.snapshot.plugins.plugin(id)?;
    plugin.skills.first().map(|skill| skill.slug.clone())
}

fn shown_skill(s: &State) -> Option<String> {
    match s.window.as_ref()?.nav.route() {
        Route::PluginSkill(_, slug) => Some(slug.clone()),
        _ => None,
    }
}
