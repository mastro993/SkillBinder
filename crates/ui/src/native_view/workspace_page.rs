//! A workspace's page on the shared skill list: only the library skills it holds, as Library rows,
//! each with the agents it is held for there and Delete, among the skills found in its folder that
//! are not in library (ADR 0036). The header draws the workspace's head and Add skill. With no
//! skill on or found it shows its empty state, and while its folder is missing a note, with every
//! control inactive.

mod agents;
mod removal;

pub(super) use removal::remove_button;

use super::NativeView;
use super::library_copies::agent_rows;
use super::library_targets::{held, sharing};
use super::skill_list::ListProfile;
use super::skill_picker::Place;
use super::snapshot_query::Entry;
use super::workspace_icons::sized_icon;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use skillbinder_design::tokens::radius;
use skillbinder_design::{EmptyState, IconSize, Notice, NoticeSize, Status, tooltip};
use skillbinder_proto::{
    CopyState, ManagedCopy, Overlap, Skill, SkillId, Targets, Workspace, WorkspaceId,
};

/// What a workspace page's row shows beyond a Library row.
pub(super) struct WorkspaceRow<'a> {
    pub workspace: &'a Workspace,
    /// The folders the workspace's directories resolve to, as its agents menu lists them.
    pub folders: &'a [Entry],
    /// How an agent that reads the skill here and in your agents treats the two copies, and the
    /// agents the active preset holds it for.
    pub overlap: Option<(Overlap, String)>,
    /// The folders holding a copy of the skill edited in place, by name.
    pub edited: Option<String>,
}

impl NativeView {
    pub(super) fn render_workspace(
        &self,
        id: &WorkspaceId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(workspace) = self.workspace(id) else {
            return div().into_any_element();
        };
        self.render_skill_list(&ListProfile::Workspace(workspace), window, cx)
    }

    /// What `skill`'s row on `workspace`'s page shows beyond a Library row, with the `folders` its
    /// directories resolve to and the library's `copies`.
    pub(super) fn workspace_row<'a>(
        &self,
        workspace: &'a Workspace,
        folders: &'a [Entry],
        skill: &Skill,
        copies: &[ManagedCopy],
    ) -> WorkspaceRow<'a> {
        WorkspaceRow {
            workspace,
            folders,
            overlap: workspace
                .overlaps
                .get(&skill.id)
                .map(|overlap| (*overlap, self.your_agents(&skill.id))),
            edited: edited_in(copies, &skill.id, folders),
        }
    }

    /// "All agents", or the names of your agents the active preset holds `skill` for.
    fn your_agents(&self, skill: &SkillId) -> String {
        let targets = self.skill_targets(skill);
        if targets == Some(&Targets::AllAgents) {
            return "All agents".to_owned();
        }
        let rows = agent_rows(&self.snapshot.agents, &self.snapshot.home);
        rows.iter()
            .filter(|row| held(targets, &sharing(row, &rows)))
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The workspace's glyph, "No skills in <workspace>", "No agents here yet" while it uses none,
    /// and Add skill.
    pub(super) fn empty_workspace(
        &self,
        workspace: &Workspace,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let add = self.add_skill_button(
            Place::Workspace(workspace.id.clone()),
            "add-skill-empty",
            cx,
        );
        EmptyState::new(
            "workspace-empty",
            format!("No skills in {}", workspace.name),
        )
        .media(sized_icon(workspace, IconSize::Lg.points(), cx))
        .when(workspace.dirs.is_empty(), |empty| {
            empty.description("No agents here yet")
        })
        .action(add)
        .into_any_element()
    }

    pub(super) fn workspace(&self, id: &WorkspaceId) -> Option<&Workspace> {
        self.snapshot
            .workspaces
            .iter()
            .find(|workspace| &workspace.id == id)
    }
}

/// The names of the `folders` holding a copy of `skill` edited in place, if any.
fn edited_in(copies: &[ManagedCopy], skill: &SkillId, folders: &[Entry]) -> Option<String> {
    let names: Vec<&str> = folders
        .iter()
        .filter(|folder| {
            copies.iter().any(|copy| {
                &copy.skill == skill
                    && copy.directory == folder.row.resolved
                    && matches!(copy.state, CopyState::Edited { .. })
            })
        })
        .map(|folder| folder.row.name.as_str())
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// The note under the header while the workspace folder is missing.
pub(super) fn missing_note() -> AnyElement {
    Notice::new("workspace-missing", "The workspace folder is missing.")
        .status(Status::Warning)
        .size(NoticeSize::Md)
        .into_any_element()
}

/// The marks after a workspace row's name: the overlap mark, the `robot` glyph in a small
/// secondary square, and the edited mark, `pencil-edit`.
pub(super) fn workspace_marks(id: &SkillId, row: &WorkspaceRow<'_>, cx: &App) -> Vec<AnyElement> {
    let theme = cx.theme();
    let overlap = row.overlap.as_ref().map(|(overlap, names)| {
        let label = overlap_label(*overlap);
        mark(
            format!("overlap-{id}"),
            "robot",
            label,
            format!("{label}\n{names}"),
        )
        .bg(theme.secondary)
        .text_color(theme.foreground)
        .into_any_element()
    });
    let edited = row.edited.as_ref().map(|names| edited_mark(id, names, cx));
    overlap.into_iter().chain(edited).collect()
}

/// The edited mark of a skill whose copy in the places `names` was changed there: `pencil-edit`,
/// muted, with the tooltip "Changed here" and the names.
pub(super) fn edited_mark(id: &SkillId, names: &str, cx: &App) -> AnyElement {
    mark(
        format!("edited-{id}"),
        "pencil-edit",
        "Changed here",
        format!("Changed here\n{names}"),
    )
    .text_color(cx.theme().muted_foreground)
    .into_any_element()
}

/// A mark holding the glyph `icon`, read as `label`, with `text` as its tooltip.
fn mark(
    id: String,
    icon: &str,
    label: &'static str,
    text: String,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(IconSize::Lg.points()))
        .rounded(px(radius::XS))
        .aria_label(label)
        .child(skillbinder_design::icon(icon).with_size(IconSize::Sm))
        .tooltip(tooltip(text))
}

/// The overlap mark's first tooltip line: how an agent reading the skill here and in your agents
/// treats the two copies.
fn overlap_label(overlap: Overlap) -> &'static str {
    match overlap {
        Overlap::Twice => "Also in your agents",
        Overlap::Hidden => "Hidden by your agents",
        Overlap::Overrides => "Overrides your agents",
        Overlap::OneCopy => "One copy is used",
    }
}

#[cfg(test)]
mod tests;
