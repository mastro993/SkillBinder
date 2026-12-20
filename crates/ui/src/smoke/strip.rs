//! A preset switch as the menu bar menu starts one: the strip holds at 50% while the run holds it,
//! keeps focus inside it, and once released ends in the toast that confirms the switch.

use super::driver::{Driver, ensure};
use crate::presets::resolved_active;
use crate::state::State;
use crate::tray::activate_preset;
use skillbinder_proto::PresetId;

const LAYER: &str = "activation-strip-layer";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    let Some((id, name)) = driver.read(inactive)? else {
        return Err("the world has no preset besides the active one".to_owned());
    };
    driver.act(move |s, _| {
        s.holds.strip = true;
        activate_preset(s, id);
    });
    driver.expect("the held strip shows the switch at 50%", |_, frame| {
        ensure(
            frame.text_of("activation-strip-label") == Some("Switching…"),
            "the strip's label is not on screen",
        )?;
        ensure(
            frame.text_of("activation-strip-percent") == Some("50%"),
            "the strip does not show 50%",
        )?;
        ensure(frame.focus_within(LAYER), "focus is outside the strip")
    })?;
    driver.keep("the held strip stays", |_, frame| {
        ensure(frame.shows("activation-strip"), "the strip ended")
    })?;
    driver.act(|s, _| s.holds.strip = false);
    let toast = format!("Switched to {name}");
    driver.expect("the toast confirms the switch", move |_, frame| {
        ensure(!frame.shows(LAYER), "the strip is still up")?;
        ensure(
            frame.text_of("toast-message") == Some(toast.as_str()),
            "the toast is not on screen",
        )
    })
}

/// The first preset that is not active, by id and name.
fn inactive(s: &State) -> Option<(PresetId, String)> {
    let library = &s.snapshot.library.as_ref()?.library;
    let active = resolved_active(&library.presets, &library.active_preset).map(|preset| &preset.id);
    let preset = library
        .presets
        .iter()
        .find(|preset| Some(&preset.id) != active)?;
    Some((preset.id.clone(), preset.name.clone()))
}
