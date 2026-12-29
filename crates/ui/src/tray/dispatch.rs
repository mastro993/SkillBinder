//! What a menu click does: the window's own work, run against the one state whether or not a
//! window shows, refused as the window refuses it (spec rules 10, 12, and 13, A7; ADR 0043).

use super::TrayAction;
use crate::activity::{Activity, Landing};
use crate::app_update::restart;
use crate::pages::library::updates::{show_updates, update_all};
use crate::presets::resolved_active;
use crate::state::State;
use crate::strip::{block, review_copies};
use rune::Tx;
use skillbinder_proto::{AppUpdateState, OrganizationChange, PresetId};

pub(super) fn dispatch(s: &mut State, action: TrayAction, tx: &mut Tx) {
    match action {
        TrayAction::OpenWindow => s.open_window(),
        TrayAction::ReviewCopies => {
            s.open_window();
            review_copies(s);
        }
        TrayAction::LibraryUpdates => show_updates(s),
        TrayAction::UpdateAll => update_all(s),
        TrayAction::ActivatePreset(id) => activate_preset(s, id),
        TrayAction::CheckAppUpdate => s.svc.client.check_app_update(),
        TrayAction::Restart => restart(s),
        TrayAction::DownloadAppUpdate => {
            if let AppUpdateState::DownloadOnly { notes_url, .. } = &s.snapshot.app_update.state {
                let _ = tx.open_url(notes_url);
            }
        }
        TrayAction::Quit => s.svc.app.quit(),
    }
}

/// Switches to preset `id` as a blocking change, refused while anything blocks one and for the
/// active preset.
pub(crate) fn activate_preset(s: &mut State, id: PresetId) {
    let Some(library) = &s.snapshot.library else {
        return;
    };
    let presets = &library.library.presets;
    let active = resolved_active(presets, &library.library.active_preset);
    let Some(preset) = presets.iter().find(|preset| preset.id == id) else {
        return;
    };
    if active.is_some_and(|active| active.id == id) {
        return;
    }
    let activity = Activity::Switching {
        preset: preset.name.clone(),
    };
    let client = s.svc.client.clone();
    let change = OrganizationChange::ActivatePreset { id };
    let switch = async move {
        let changed = client.change_organization(change).await;
        changed.map(|_| Landing::default())
    };
    block(s, activity, switch, |_, _| {});
}
