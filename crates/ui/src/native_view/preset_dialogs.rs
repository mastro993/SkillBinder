//! Deleting a preset: its skills stay in the library, and deleting the active preset activates
//! the Default preset, so the confirmation states the skills that switch adds and removes.

use super::presets::switch_note;
use super::progress_strip::{Activity, Landing};
use super::{DialogState, Effect, NativeView};
use gpui_kit::component::dialog::Dialog;
use gpui_kit::{Context, ParentElement, Styled, div, px};
use skillbinder_design::tokens::space;
use skillbinder_design::{Button, DialogFooter, DialogHeader, DialogSize};
use skillbinder_proto::{DeletePreview, OrganizationChange};

impl NativeView {
    pub(super) fn delete_preset_dialog(
        &self,
        dialog: Dialog,
        preview: &DeletePreview,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let busy = self.working();
        let id = preview.preset.id.clone();
        let revision = preview.revision.clone();
        // Deleting the active preset activates Default, which the strip blocks the app for.
        let active = preview
            .switch
            .is_some()
            .then(|| preview.preset.name.clone());
        let delete = Button::new("delete-confirm")
            .label("Delete preset")
            .danger()
            .inactive(busy)
            .on_click(cx.listener(move |view, _, _, cx| {
                let client = view.client.clone();
                let change = OrganizationChange::DeletePreset {
                    id: id.clone(),
                    revision: revision.clone(),
                };
                let Some(preset) = active.clone() else {
                    return view.run(
                        async move {
                            client
                                .change_organization(change)
                                .await
                                .map(|_| Effect::CloseDialog)
                        },
                        cx,
                    );
                };
                // The strip takes over from the confirmation.
                view.dialog = DialogState::None;
                view.block(
                    Activity::DeletingActive { preset },
                    async move {
                        client.change_organization(change).await?;
                        Ok(Landing::default())
                    },
                    cx,
                );
            }));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(space::MD))
            .child(format!(
                "Delete {}? Its {} skills stay in the library.",
                preview.preset.name, preview.affected_skills
            ))
            .children(preview.switch.as_ref().map(switch_note));
        let footer = DialogFooter::new()
            .secondary(self.dialog_cancel("delete-cancel", cx))
            .primary(delete);
        self.dialog_frame(DialogSize::Standard, DialogHeader::new("Delete preset"), cx)
            .footer(footer)
            .apply(dialog, cx)
            .child(body)
    }
}
