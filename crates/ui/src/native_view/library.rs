//! The Library page: every library skill, or one folder's, on the shared skill list, each showing
//! where it is on, or, on the Plugins tab, your plugin agents' plugins. With no skill in the
//! library it offers Scan for skills, and on a folder's tab with no skill it says so.

use super::NativeView;
use super::skill_list::ListProfile;
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Window, div};
use skillbinder_design::{EmptyState, Notice, NoticeSize};
use skillbinder_proto::{Folder, FolderId};

/// Library's header tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum LibraryTab {
    /// Every library skill.
    #[default]
    All,
    /// Your plugin agents' plugins (ADR 0041).
    Plugins,
    /// One folder's library skills.
    Folder(FolderId),
}

impl NativeView {
    pub(super) fn render_library(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.snapshot.library.is_none() || self.active_preset_id().is_none() {
            return div()
                .child("Finish onboarding to open your library.")
                .into_any_element();
        }
        if self.library_tab == LibraryTab::Plugins {
            return self.render_plugins_tab(window, cx);
        }
        let profile = ListProfile::Library {
            folder: self.shown_folder(),
        };
        self.render_skill_list(&profile, window, cx)
    }

    /// A notice under the header while the active preset holds no skills.
    pub(super) fn empty_scope_note(&self) -> Option<AnyElement> {
        let library = self.snapshot.library.as_ref()?;
        let active = self.active_preset_id()?;
        let holds = library
            .library
            .skills
            .iter()
            .any(|skill| skill.presets.contains_key(&active));
        if holds {
            return None;
        }
        Some(
            Notice::new(
                "library-none-active",
                format!("No skills active in {}", self.active_preset_name()),
            )
            .size(NoticeSize::Md)
            .into_any_element(),
        )
    }

    /// Library with nothing to list: the chosen `folder` holds no skill, or the library none.
    pub(super) fn library_nothing(
        &self,
        folder: Option<&Folder>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match folder {
            Some(folder) => {
                EmptyState::new("library-empty", format!("No skills in {}", folder.name))
                    .icon("folder")
                    .into_any_element()
            }
            None => self.library_empty(cx),
        }
    }
}
