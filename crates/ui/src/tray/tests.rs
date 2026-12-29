use super::fake::FakeTray;
use crate::activity::Activity;
use crate::presets::resolved_active;
use crate::snapshot_query::fixture::Fixture;
use crate::state::{Change, Route};
use crate::testing::World;
use rune::{CloseResponse, TrayEvent};
use skillbinder_proto::{
    AppSnapshot, AppUpdateState, AppVersion, CopyState, ManagedCopy, OrganizationChange, PresetId,
    SkillId,
};

/// Turns the Show in menu bar switch `on` or off, as Settings saves it.
fn switch(world: &mut World, on: bool) {
    let client = world.rt.state.svc.client.clone();
    let mut preferences = client.snapshot().preferences.clone();
    preferences.show_in_tray = on;
    let saved = world.block_on(client.save_preferences(preferences));
    assert!(saved.is_ok(), "{saved:?}");
}

fn close_window(world: &mut World) {
    assert_eq!(world.rt.request_close(), CloseResponse::Close);
    world.frame();
    assert!(world.rt.state.window.is_none());
}

#[test]
fn the_icon_shows_at_launch_and_follows_the_switch() {
    let mut world = World::live();
    assert!(world.tray.up());
    let rows = world.tray.rows();
    assert_eq!(
        rows[rows.len() - 3..],
        ["Open SkillBinder", "---", "Quit SkillBinder ⌘Q"]
    );
    switch(&mut world, false);
    let tray = world.tray.clone();
    world.until("the icon comes down", |_| !tray.up());
    // The window is open, so the app runs on.
    assert!(!world.rt.state.unseen());
    switch(&mut world, true);
    world.until("the icon goes up again", |_| tray.up());
}

// Rune's headless runtime takes no quit from `AppHandle::quit`, so these read the state that
// decides it; the real app's quit is a native check.

#[test]
fn with_the_icon_shown_closing_the_last_window_keeps_the_app_and_turning_it_off_quits() {
    let mut world = World::live();
    close_window(&mut world);
    assert!(!world.rt.state.unseen());
    switch(&mut world, false);
    let tray = world.tray.clone();
    world.until("the icon comes down", |_| !tray.up());
    assert!(world.rt.state.unseen());
}

#[test]
fn with_no_tray_host_closing_the_last_window_quits() {
    let mut world = World::live();
    world.tray.host(false);
    world.frame();
    close_window(&mut world);
    assert!(world.rt.state.unseen());
}

#[test]
fn a_refused_icon_leaves_quit_on_close_until_the_switch_tries_again() {
    let tray = FakeTray::default();
    tray.refuse(true);
    let mut world = World::live_with(tray.clone());
    assert!(!tray.up());
    tray.refuse(false);
    world.pass(0.5);
    assert!(!tray.up(), "it isn't asked again on every frame");
    switch(&mut world, false);
    world.until("the switch turns off", |rt| {
        !rt.state.snapshot.preferences.show_in_tray
    });
    switch(&mut world, true);
    world.until("the switch tries again", |_| tray.up());
}

#[test]
fn with_a_refused_icon_closing_the_last_window_quits() {
    let tray = FakeTray::default();
    tray.refuse(true);
    let mut world = World::live_with(tray);
    close_window(&mut world);
    assert!(world.rt.state.unseen());
}

#[test]
fn a_tray_host_that_goes_away_with_no_window_open_opens_it() {
    let mut world = World::live();
    close_window(&mut world);
    world.tray.host(false);
    world.frame();
    assert!(world.rt.state.window.is_some());
}

#[test]
fn a_background_launch_that_learns_no_tray_host_shows_no_window() {
    let mut world = World::background_with(FakeTray::unhosted());
    world.tray.host(false);
    world.frame();
    assert!(world.rt.state.window.is_none());
}

#[test]
fn open_skillbinder_brings_the_window_back_on_library() {
    let mut world = World::live();
    world.rt.state.navigate(|nav| nav.go(Route::Sync));
    close_window(&mut world);
    world.tray.pick("open-window");
    world.frame();
    let window = world.rt.state.window.as_ref();
    assert_eq!(
        window.map(|window| window.nav.route()),
        Some(&Route::Library)
    );
}

#[test]
fn the_failed_update_item_opens_library_on_updates_from_any_page() {
    let mut world = World::live();
    world.rt.state.navigate(|nav| nav.go(Route::Sync));
    world.tray.pick("library-updates");
    world.frame();
    let window = world.rt.state.window.as_ref();
    assert_eq!(
        window.map(|window| window.nav.route()),
        Some(&Route::Library)
    );
    let filter = window.map(|window| window.pages.library.filter.updates);
    assert_eq!(
        filter,
        Some(true),
        "Library narrows to the skills with updates"
    );
}

#[test]
fn the_attention_item_opens_the_review_of_the_copies_that_wait() {
    let mut snapshot = Fixture::new().build();
    if let Some(library) = &mut snapshot.library {
        library.copies = vec![ManagedCopy {
            skill: SkillId("pdf".into()),
            directory: "/home/.claude/skills".into(),
            state: CopyState::Conflict,
        }];
    }
    let mut world = World::showing(snapshot);
    world.tray.pick("review-copies");
    world.frame();
    assert!(world.shows("copies-review-dialog"));
}

#[test]
fn every_click_shows_the_menu_except_a_left_click_on_windows_which_opens_the_window() {
    let mut world = World::live();
    assert_eq!(world.tray.menu_on_primary_click(), !cfg!(windows));
    close_window(&mut world);
    world.tray.send(TrayEvent::Activate { token: None });
    world.frame();
    assert!(world.rt.state.window.is_some());
}

/// Creates presets `names` in the library and returns their ids.
fn presets(world: &mut World, names: &[&str]) -> Vec<PresetId> {
    let client = world.rt.state.svc.client.clone();
    for name in names {
        let change = OrganizationChange::CreatePreset {
            name: (*name).to_owned(),
        };
        let created = world.block_on(client.change_organization(change));
        assert!(created.is_ok(), "{created:?}");
    }
    let snapshot = client.snapshot();
    let library = snapshot.library.as_ref().map(|library| &library.library);
    let presets = library
        .map(|library| library.presets.as_slice())
        .unwrap_or_default();
    names
        .iter()
        .filter_map(|name| presets.iter().find(|preset| preset.name == *name))
        .map(|preset| preset.id.clone())
        .collect()
}

#[test]
fn a_preset_picked_in_the_menu_switches_through_the_gate_and_the_menu_shows_it() {
    let mut world = World::live();
    let ids = presets(&mut world, &["Review", "Writing"]);
    let [review, writing] = &ids[..] else {
        panic!("the presets were not created");
    };
    let tray = world.tray.clone();
    world.until("the menu lists the presets", |_| {
        tray.rows().contains(&"[ ] Review".to_owned())
    });
    world.tray.pick(&format!("preset:{}", review.0));
    world.frame();
    let switching = Some(Change::Running(Activity::Switching {
        preset: "Review".into(),
    }));
    assert_eq!(world.rt.state.gate.change, switching);
    let rows = world.tray.rows();
    assert!(
        rows.iter()
            .any(|row| row.starts_with("Switching to Review…")),
        "{rows:?}"
    );
    assert!(rows.contains(&"[ ] Writing (off)".to_owned()), "{rows:?}");
    // The gate refuses a second switch while the first runs.
    world.tray.pick(&format!("preset:{}", writing.0));
    world.frame();
    assert_eq!(world.rt.state.gate.change, switching);
    world.until("the switch lands", |rt| rt.state.gate.change.is_none());
    world.until("the menu checks Review", |_| {
        tray.rows().contains(&"[x] Review".to_owned())
    });
    assert!(world.tray.rows().contains(&"[ ] Writing".to_owned()));
}

#[test]
fn a_click_on_the_active_preset_sends_the_menu_again_as_the_model_has_it() {
    let mut world = World::live();
    let library = world.rt.state.snapshot.library.as_ref();
    let active = library
        .and_then(|library| {
            resolved_active(&library.library.presets, &library.library.active_preset)
        })
        .map(|preset| preset.id.clone());
    let Some(active) = active else {
        panic!("the library has no active preset");
    };
    let (rows, sent) = (world.tray.rows(), world.tray.sent());
    world.tray.pick(&format!("preset:{}", active.0));
    world.frame();
    assert!(world.rt.state.gate.change.is_none());
    assert_eq!(world.tray.sent(), sent + 1);
    assert_eq!(world.tray.rows(), rows);
}

#[test]
fn the_glyph_shows_the_dot_and_on_linux_follows_the_desktop() -> Result<(), rune::TrayError> {
    let live = World::live();
    assert_eq!(live.tray.icon(), Some(super::icon::icon(false, false)?));
    let mut snapshot = AppSnapshot::clone(&live.rt.state.snapshot);
    drop(live);
    snapshot.app_update.state = AppUpdateState::Ready {
        version: AppVersion {
            major: 0,
            minor: 2,
            patch: 0,
            beta: None,
        },
        notes_url: "https://example.invalid/notes".into(),
    };
    let mut world = World::showing(snapshot);
    assert_eq!(world.tray.icon(), Some(super::icon::icon(false, true)?));
    world.tray.send(TrayEvent::ThemeChanged(true));
    world.frame();
    assert_eq!(world.tray.icon(), Some(super::icon::icon(true, true)?));
    Ok(())
}

#[test]
fn a_switch_the_engine_refuses_shows_why_and_leaves_the_previous_preset_checked() {
    let mut world = World::live();
    let tray = world.tray.clone();
    let checked = tray.rows().into_iter().find(|row| row.starts_with("[x] "));
    assert!(checked.is_some(), "a preset is checked");
    // The window knows a preset the engine doesn't, so the engine refuses the switch.
    world.rt.update(|s, _| {
        let gone = PresetId("gone".into());
        if let Some(library) = &mut std::sync::Arc::make_mut(&mut s.snapshot).library {
            let presets = &mut library.library.presets;
            if let Some(mut preset) = presets.first().cloned() {
                (preset.id, preset.name) = (gone.clone(), "Review".into());
                presets.push(preset);
            }
        }
        super::dispatch::activate_preset(s, gone);
    });
    world.frame();
    let switching = Some(Change::Running(Activity::Switching {
        preset: "Review".into(),
    }));
    assert_eq!(world.rt.state.gate.change, switching);
    world.until("the switch ends", |rt| rt.state.gate.change.is_none());
    assert!(world.shows("global-error"));
    assert!(!world.shows("toast-message"));
    let now = tray.rows().into_iter().find(|row| row.starts_with("[x] "));
    assert_eq!(now, checked, "the previous preset stays checked");
}
