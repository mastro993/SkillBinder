//! The view's side of a workspace skill's folders: saving where it is on.

use super::super::{Effect, NativeView};
use gpui_kit::Context;
use skillbinder_proto::{SkillId, WorkspaceId, WorkspaceTargets};

impl NativeView {
    /// Holds `skill` in workspace `id` for `targets`, or deactivates it there, saving at once.
    pub(in crate::native_view) fn set_workspace_skill(
        &mut self,
        id: WorkspaceId,
        skill: SkillId,
        targets: Option<WorkspaceTargets>,
        cx: &mut Context<Self>,
    ) {
        let client = self.client.clone();
        self.run(
            async move {
                client
                    .set_workspace_skill(id, skill, targets)
                    .await
                    .map(|()| Effect::None)
            },
            cx,
        );
    }
}
