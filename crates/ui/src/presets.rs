mod looks;

pub(crate) use looks::{color_name, glyph, glyph_name, workspace_glyph};

use rune::{Color, El, el};
use rune_kit::Kit;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::kit::Extra;
use skillbinder_design::sidebar::{
    PRESET_NEUTRAL_OPACITY, PRESET_TINT_OPACITY, PRESET_TINT_OPACITY_DARK,
};
use skillbinder_design::tokens::{radius, space};
use skillbinder_proto::{AppSnapshot, Preset, PresetColor, PresetId, PresetSwitch, SkillId};

/// The chosen preset while it exists, otherwise the Default preset.
pub(crate) fn resolved_active<'a>(presets: &'a [Preset], chosen: &PresetId) -> Option<&'a Preset> {
    presets
        .iter()
        .find(|preset| &preset.id == chosen)
        .or_else(|| presets.iter().find(|preset| preset.is_default()))
        .or_else(|| presets.first())
}

/// The active preset, once a library is loaded.
pub(crate) fn active_preset(snapshot: &AppSnapshot) -> Option<&Preset> {
    let library = &snapshot.library.as_ref()?.library;
    resolved_active(&library.presets, &library.active_preset)
}

/// The ink of a preset's `color`: its palette color in `k`'s theme, its custom color, or the
/// muted text color for a preset with none.
pub(crate) fn preset_ink(color: Option<PresetColor>, k: &Kit) -> Color {
    let extra = k.ext::<Extra>();
    match color {
        None => k.c.text_muted,
        Some(PresetColor::Gray) => extra.preset_gray,
        Some(PresetColor::Red) => extra.preset_red,
        Some(PresetColor::Orange) => extra.preset_orange,
        Some(PresetColor::Yellow) => extra.preset_yellow,
        Some(PresetColor::Green) => extra.preset_green,
        Some(PresetColor::Blue) => extra.preset_blue,
        Some(PresetColor::Purple) => extra.preset_purple,
        Some(PresetColor::Pink) => extra.preset_pink,
        Some(PresetColor::Custom(rgb)) => Color::srgb(rgb.get()),
    }
}

/// The chip naming `preset`, where a place's changes for your agents are saved.
pub(crate) fn preset_chip(key: &'static str, preset: &Preset, k: &Kit) -> El {
    let dot = el()
        .size(space::SM, space::SM)
        .radius(radius::FULL)
        .fill(preset_ink(preset.color, k));
    let name = ChipTone::Outline.label(preset.name.as_str(), k);
    chip(ChipTone::Outline, [dot, name], k)
        .key(key)
        .help(format!("Saved to {}", preset.name))
}

/// The active preset's row fill: its color, faint, or for a preset with no color the selection
/// fill, fainter than a selected page's.
pub(crate) fn active_fill(color: Option<PresetColor>, k: &Kit) -> Color {
    match color {
        None => k.c.pressed.alpha(PRESET_NEUTRAL_OPACITY),
        Some(_) if k.dark => preset_ink(color, k).alpha(PRESET_TINT_OPACITY_DARK),
        Some(_) => preset_ink(color, k).alpha(PRESET_TINT_OPACITY),
    }
}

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
