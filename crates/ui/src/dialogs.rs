pub(crate) mod add_repository;
pub(crate) mod copies_review;
pub(crate) mod copy_changed;
mod delete_folder;
pub(crate) mod delete_preset;
pub(crate) mod first_launch;
pub(crate) mod import_skills;
pub(crate) mod install_plugin;
pub(crate) mod remove_from_workspace;
pub(crate) mod remove_repository;
pub(crate) mod remove_workspace;
pub(crate) mod resolve_sync;
pub(crate) mod skill_detail;
pub(crate) mod skill_picker;
pub(crate) mod sync;
mod tick_row;
pub(crate) mod uninstall_plugin;
pub(crate) mod update_review;

pub(crate) use copies_review::Review;
pub(crate) use delete_folder::DeleteFolder;
pub(crate) use import_skills::ImportSkills;
pub(crate) use skill_picker::SkillPicker;
pub(crate) use update_review::UpdateReview;

use crate::state::State;
use rune::{El, row};
use rune_kit::Kit;
use skillbinder_design::tokens::space;
use skillbinder_proto::{AppSnapshot, WorkspaceId};

#[derive(Default)]
pub(crate) enum DialogState {
    #[default]
    None,
    AddRepository(Box<add_repository::AddRepository>),
    DeleteFolder(DeleteFolder),
    /// The review of the copies that wait for the user.
    CopiesReview(Review),
    /// The edited copies a removal left.
    CopyChanged(copy_changed::CopyChanged),
    ImportSkills(Box<ImportSkills>),
    /// A plugin row's Install, which asks first, naming what it runs (P11).
    InstallPlugin(Box<install_plugin::Pending>),
    /// Onboarding's Review list: the Import skills dialog over the import step's own list, which
    /// outlives it (O7).
    FirstImport,
    DeletePreset(delete_preset::DeletePreset),
    /// What the launch asks before anything else: to move to Applications, or to add SkillBinder
    /// to the applications menu.
    FirstLaunch(first_launch::FirstLaunch),
    RemoveFromWorkspace(remove_from_workspace::RemoveFromWorkspace),
    RemoveRepository(Box<remove_repository::RemoveRepository>),
    RemoveWorkspace(remove_workspace::RemoveWorkspace),
    /// Resolve…: the side to keep of each skill changed on both sides (Y9).
    ResolveSync(resolve_sync::ResolveSync),
    /// What a skill of Explore is before it is installed.
    SkillDetail(Box<skill_detail::SkillDetail>),
    SkillPicker(Box<SkillPicker>),
    /// What the Sync page asks before it writes, or for a branch or a device's name.
    Sync(Box<sync::SyncDialog>),
    /// A plugin row's Uninstall, which asks first (A1).
    UninstallPlugin(uninstall_plugin::UninstallPlugin),
    /// The changes one skill's update makes, before it lands (ADR 0037).
    UpdateReview(UpdateReview),
}

impl DialogState {
    /// Whether the dialog's operation runs, which only its landing ends.
    pub(crate) fn holds(&self) -> bool {
        match self {
            DialogState::None => false,
            DialogState::DeleteFolder(dialog) => dialog.pending(),
            DialogState::DeletePreset(dialog) => dialog.pending(),
            DialogState::FirstLaunch(dialog) => dialog.pending(),
            DialogState::RemoveRepository(dialog) => dialog.pending(),
            DialogState::RemoveWorkspace(dialog) => dialog.pending(),
            DialogState::Sync(dialog) => dialog.pending(),
            DialogState::UpdateReview(dialog) => dialog.updating(),
            DialogState::AddRepository(_)
            | DialogState::CopiesReview(_)
            | DialogState::CopyChanged(_)
            | DialogState::RemoveFromWorkspace(_)
            | DialogState::ImportSkills(_)
            | DialogState::InstallPlugin(_)
            | DialogState::FirstImport
            | DialogState::ResolveSync(_)
            | DialogState::SkillDetail(_)
            | DialogState::SkillPicker(_)
            | DialogState::UninstallPlugin(_) => false,
        }
    }

    /// Follows `snapshot`: the skill picker closes once the place it adds to is gone, the
    /// question about edited copies once none of them asks, and one of Sync's once what it asks
    /// about is gone.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        let done = match self {
            DialogState::SkillPicker(picker) => picker.is_gone(snapshot),
            DialogState::CopyChanged(dialog) => dialog.is_answered(snapshot),
            DialogState::ResolveSync(_) => snapshot.sync.conflicts.is_empty(),
            DialogState::Sync(dialog) => dialog.is_gone(snapshot),
            DialogState::None
            | DialogState::AddRepository(_)
            | DialogState::DeleteFolder(_)
            | DialogState::CopiesReview(_)
            | DialogState::ImportSkills(_)
            | DialogState::InstallPlugin(_)
            | DialogState::FirstImport
            | DialogState::DeletePreset(_)
            | DialogState::FirstLaunch(_)
            | DialogState::RemoveFromWorkspace(_)
            | DialogState::RemoveRepository(_)
            | DialogState::RemoveWorkspace(_)
            | DialogState::SkillDetail(_)
            | DialogState::UninstallPlugin(_)
            | DialogState::UpdateReview(_) => false,
        };
        if done {
            *self = DialogState::None;
        }
    }
}

/// The open dialog, in a window `window` wide and tall.
pub(crate) fn view(
    s: &State,
    dialog: &DialogState,
    window: (f32, f32),
    k: &Kit,
    layer: &mut Vec<El>,
) {
    match dialog {
        DialogState::None => {}
        DialogState::AddRepository(dialog) => add_repository::view(s, dialog, k, layer),
        DialogState::DeleteFolder(dialog) => delete_folder::view(s, dialog, k, layer),
        DialogState::CopiesReview(review) => copies_review::view(s, review, k, layer),
        DialogState::CopyChanged(dialog) => copy_changed::view(s, dialog, k, layer),
        DialogState::ImportSkills(dialog) => import_skills::view(s, dialog, window, k, layer),
        DialogState::InstallPlugin(pending) => install_plugin::view(s, pending, k, layer),
        DialogState::FirstImport => {
            let first = s.window.as_ref().and_then(|w| w.onboarding.import.as_ref());
            if let Some(list) = first {
                import_skills::view(s, list, window, k, layer);
            }
        }
        DialogState::DeletePreset(dialog) => delete_preset::view(s, dialog, k, layer),
        DialogState::FirstLaunch(dialog) => first_launch::view(s, dialog, k, layer),
        DialogState::RemoveFromWorkspace(dialog) => {
            remove_from_workspace::view(s, dialog, k, layer);
        }
        DialogState::RemoveRepository(dialog) => remove_repository::view(s, dialog, k, layer),
        DialogState::RemoveWorkspace(dialog) => remove_workspace::view(s, dialog, k, layer),
        DialogState::ResolveSync(dialog) => resolve_sync::view(s, dialog, k, layer),
        DialogState::SkillDetail(detail) => skill_detail::view(s, detail, window, k, layer),
        DialogState::SkillPicker(picker) => skill_picker::view(s, picker, window, k, layer),
        DialogState::Sync(dialog) => sync::view(s, dialog, k, layer),
        DialogState::UninstallPlugin(dialog) => uninstall_plugin::view(s, dialog, k, layer),
        DialogState::UpdateReview(dialog) => update_review::view(s, dialog, window, k, layer),
    }
}

fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::None;
    }
}

/// A dialog's footer, whose band Kit pads and aligns: its two buttons.
fn footer(secondary: El, primary: El) -> El {
    row().gap(space::MD).child(secondary).child(primary)
}

/// Workspace `id`'s name, as a question about it reads it.
fn workspace_name<'a>(s: &'a State, id: &WorkspaceId) -> &'a str {
    let mut workspaces = s.snapshot.workspaces.iter();
    let workspace = workspaces.find(|workspace| &workspace.id == id);
    workspace.map_or("this workspace", |workspace| workspace.name.as_str())
}
