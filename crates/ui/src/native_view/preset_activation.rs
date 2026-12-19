//! The active preset and the skills it configures: selecting a preset activates it, which writes
//! and removes your agents' copies, and turning a skill on or off changes the active preset's
//! skills and saves at once.

use super::NativeView;
use super::presets::{activate, resolved_active, switching};
use super::progress_strip::{Activity, Landing};
use gpui_kit::Context;
use skillbinder_proto::{
    AppResult, LibrarySnapshot, OrganizationChange, Preset, PresetId, SkillId,
};
use std::future::Future;

impl NativeView {
    /// The preset whose configuration the app edits: one just clicked while its activation is
    /// saved, otherwise the library's active preset.
    pub(super) fn active_preset<'a>(&self, library: &'a LibrarySnapshot) -> Option<&'a Preset> {
        resolved_active(
            &library.library.presets,
            self.active_preset
                .as_ref()
                .unwrap_or(&library.library.active_preset),
        )
    }

    /// The identity of the active preset, resolved against the current library.
    pub(super) fn active_preset_id(&self) -> Option<PresetId> {
        self.snapshot
            .library
            .as_ref()
            .and_then(|library| self.active_preset(library))
            .map(|preset| preset.id.clone())
    }

    /// The active preset's display name, as the sidebar shows it.
    pub(super) fn active_preset_name(&self) -> String {
        self.snapshot
            .library
            .as_ref()
            .and_then(|library| self.active_preset(library))
            .map_or_else(|| "Default".to_owned(), |preset| preset.name.clone())
    }

    /// Activates preset `id`, showing it active at once while the engine saves the choice and
    /// writes your agents' copies to match it; the progress strip blocks the app meanwhile.
    pub(crate) fn set_active_preset(&mut self, id: PresetId, cx: &mut Context<Self>) {
        if self.active_preset_id().as_ref() == Some(&id) {
            return;
        }
        let Some(activity) = switching(&self.snapshot, &id) else {
            return;
        };
        let operation = activate(self.client.clone(), id.clone());
        self.block_change(activity, Some(id), operation, cx);
    }

    /// Runs `operation`, a blocking change, under the strip; `preset`, when it activates one,
    /// shows active at once. Refused while the app is blocked.
    pub(crate) fn block_change<F>(
        &mut self,
        activity: Activity,
        preset: Option<PresetId>,
        operation: F,
        cx: &mut Context<Self>,
    ) where
        F: Future<Output = AppResult<Landing>> + Send + 'static,
    {
        // Checked before the optimistic preset is set, which `block` could not undo.
        if self.blocked() {
            return;
        }
        if preset.is_some() {
            self.active_preset = preset;
        }
        self.block(activity, operation, cx);
    }

    /// Whether the active preset holds `skill`.
    pub(super) fn skill_active(&self, skill: &SkillId) -> bool {
        let Some(active) = self.active_preset_id() else {
            return false;
        };
        self.snapshot
            .library
            .as_ref()
            .and_then(|library| library.library.skills.iter().find(|held| &held.id == skill))
            .is_some_and(|held| held.presets.contains_key(&active))
    }

    /// Adds `skill` to the active preset, or removes it, saving the change at once.
    pub(super) fn toggle_activation(
        &mut self,
        skill: SkillId,
        active: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.active_preset_id() else {
            return;
        };
        let change = if active {
            OrganizationChange::AddToPreset {
                id,
                skills: vec![skill],
            }
        } else {
            OrganizationChange::RemoveFromPreset {
                id,
                skills: vec![skill],
            }
        };
        self.change_organization(change, cx);
    }
}
