//! The active preset as every surface resolves it, switching to a preset, and what deleting the
//! active one does for your agents: the window, the menu, and the command share these.

use super::progress_strip::{Activity, Landing};
use skillbinder_client::Client;
use skillbinder_proto::{
    AppResult, AppSnapshot, OrganizationChange, Preset, PresetId, PresetSwitch, SkillId,
};

/// Switching to preset `id`, while it exists in `snapshot`.
pub(crate) fn switching(snapshot: &AppSnapshot, id: &PresetId) -> Option<Activity> {
    let library = snapshot.library.as_ref()?;
    let preset = library.library.presets.iter().find(|p| &p.id == id)?;
    Some(Activity::Switching {
        preset: preset.name.clone(),
    })
}

/// The change that activates preset `id`, writing and removing your agents' copies to match it.
pub(crate) async fn activate(client: Client, id: PresetId) -> AppResult<Landing> {
    let change = OrganizationChange::ActivatePreset { id };
    client.change_organization(change).await?;
    Ok(Landing::default())
}

/// The chosen preset while it exists, otherwise the Default preset.
pub(crate) fn resolved_active<'a>(presets: &'a [Preset], chosen: &PresetId) -> Option<&'a Preset> {
    presets
        .iter()
        .find(|preset| &preset.id == chosen)
        .or_else(|| presets.iter().find(|preset| preset.is_default()))
        .or_else(|| presets.first())
}

/// What activating the Default preset in the deleted one's place does for your agents.
pub(crate) fn switch_note(switch: &PresetSwitch) -> String {
    let list = |skills: &[SkillId]| {
        skills
            .iter()
            .map(SkillId::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let changes = match (switch.adds.as_slice(), switch.removes.as_slice()) {
        ([], []) => return "Default becomes the active preset, with the same skills.".to_owned(),
        (adds, []) => format!("adds {}", list(adds)),
        ([], removes) => format!("removes {}", list(removes)),
        (adds, removes) => format!("adds {} and removes {}", list(adds), list(removes)),
    };
    format!("Default becomes the active preset, which {changes} for your agents.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use skillbinder_proto::{PresetIcon, PresetSwitch};

    fn preset(id: &str, name: &str, position: u32) -> Preset {
        Preset {
            id: PresetId(id.to_owned()),
            name: name.to_owned(),
            position,
            color: None,
            icon: PresetIcon::Layers,
        }
    }

    #[test]
    fn the_chosen_preset_wins_while_it_exists_and_default_returns_otherwise() {
        let presets = [
            preset("default", "Default", 0),
            preset("review", "Review", 1),
        ];
        let chosen = |id: &str| PresetId(id.to_owned());
        assert_eq!(
            resolved_active(&presets, &chosen("review")).map(|p| p.name.as_str()),
            Some("Review")
        );
        assert_eq!(
            resolved_active(&presets, &chosen("gone")).map(|p| p.name.as_str()),
            Some("Default")
        );
    }

    fn skills(slugs: &[&str]) -> Vec<SkillId> {
        slugs
            .iter()
            .map(|slug| SkillId((*slug).to_owned()))
            .collect()
    }

    #[test]
    fn the_switch_note_names_what_default_adds_and_removes() {
        let switch = |adds: &[&str], removes: &[&str]| PresetSwitch {
            adds: skills(adds),
            removes: skills(removes),
        };
        assert_eq!(
            switch_note(&switch(&["pdf"], &["docx", "xlsx"])),
            "Default becomes the active preset, which adds pdf and removes docx, xlsx for your \
             agents."
        );
        assert_eq!(
            switch_note(&switch(&[], &["docx"])),
            "Default becomes the active preset, which removes docx for your agents."
        );
        assert_eq!(
            switch_note(&switch(&[], &[])),
            "Default becomes the active preset, with the same skills."
        );
    }
}
