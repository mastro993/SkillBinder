//! The view's side of a library skill's agents: reading and saving the active preset's targets.

use super::super::NativeView;
use gpui_kit::Context;
use skillbinder_proto::{OrganizationChange, SkillId, Targets};

impl NativeView {
    /// The agents the active preset holds `skill` for, while it holds it.
    pub(in crate::native_view) fn skill_targets(&self, skill: &SkillId) -> Option<&Targets> {
        let library = self.snapshot.library.as_ref()?;
        let active = self.active_preset(library)?;
        library
            .library
            .skills
            .iter()
            .find(|held| &held.id == skill)?
            .presets
            .get(&active.id)
    }

    /// Holds `skill` in the active preset for `targets`; no agents removes it from the preset.
    pub(in crate::native_view) fn set_targets(
        &mut self,
        skill: SkillId,
        targets: Targets,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.active_preset_id() else {
            return;
        };
        self.change_organization(OrganizationChange::SetTargets { id, skill, targets }, cx);
    }
}
