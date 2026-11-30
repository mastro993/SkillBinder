//! A workspace row's agents button and its menu. The button shows a logo stack of the folders that
//! hold the skill, then "All agents", the one folder's name, or how many hold it, and a chevron. The
//! menu is the Library popover's surface, opened below the button and lined up with its trailing
//! edge: All agents, then a checkbox row per folder the workspace uses. Each change saves at once
//! and the menu stays open; unticking the last folder closes it and asks before removing the
//! skill. While a change runs, the progress strip is up, or the folder is missing, it is inert.

use super::super::controls::reader_logo;
use super::super::library_items::ITEM_GROUP;
use super::super::place_popover::PlacePopover;
use super::super::snapshot_query::Entry;
use super::super::workspace_targets::{
    all_agents_toggled, folders, held, held_folders, targets_label, toggled,
};
use super::super::{DialogState, NativeView};
use gpui_kit::base::{Checkbox as MenuCheckbox, RoleOverride};
use gpui_kit::component::{ActiveTheme, Sizable, v_flex};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder, px,
};
use skillbinder_design::menu::{self, DISABLED_OPACITY, MIN_WIDTH};
use skillbinder_design::tokens::{radius, space, text};
use skillbinder_design::{AvatarStack, Checkbox, IconSize, Level, Logo, focus_ring, icon, tooltip};

use skillbinder_proto::{SkillId, Workspace, WorkspaceId, WorkspaceTargets};

/// One menu row: its element id, whether it is ticked, its leading avatar, its name, its tooltip,
/// and the targets it saves, `None` asking before removing the skill.
struct Item {
    id: String,
    checked: bool,
    logo: Option<Logo>,
    name: String,
    tip: String,
    next: Option<WorkspaceTargets>,
    disabled: bool,
}

impl NativeView {
    /// The agents button of `skill`'s row, opening or closing its menu.
    pub(in crate::native_view) fn workspace_agents_button(
        &self,
        workspace: &Workspace,
        folders: &[Entry],
        skill: &SkillId,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let targets = workspace.skills.get(skill);
        let held = held_folders(targets, folders, &workspace.dirs);
        let label = targets_label(targets, &held);
        let open = self.popover_open(skill);
        let inert = self.blocked() || workspace.missing;
        let theme = cx.theme();
        let fill = theme.muted;
        let rest = if open { fill } else { Level::Flat.fill(theme) };
        let logos: Vec<Logo> = held
            .iter()
            .map(|folder| reader_logo(&folder.row.reader))
            .collect();
        let names: Vec<String> = held.iter().map(|folder| folder.row.name.clone()).collect();
        let (toggle, key) = (skill.clone(), skill.clone());
        text::CAPTION
            .apply(div().id(format!("workspace-agents-{skill}")))
            .relative()
            .flex()
            .flex_shrink(1.)
            .min_w_0()
            .items_center()
            .gap(px(space::SM))
            .h(px(space::CONTROL_SM))
            .pl(px(space::XS))
            .pr(px(space::SM))
            .rounded(px(radius::SM))
            .text_color(theme.muted_foreground)
            .tab_index(0)
            .role(Role::Button)
            .aria_label(format!("Agents: {label}"))
            .aria_expanded(open)
            .when(open, |button| button.bg(fill))
            .when_some(self.open_popover_cells(skill), |button, cells| {
                button.child(
                    canvas(
                        move |bounds, window, _| cells.record_trigger(bounds, window),
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            })
            .when(!logos.is_empty(), |button| {
                button.child(
                    AvatarStack::new(logos)
                        .names(format!("workspace-agents-more-{skill}"), names)
                        .ring(rest)
                        .hover_ring(ITEM_GROUP, fill),
                )
            })
            // A tile narrower than the label truncates it.
            .child(div().min_w_0().truncate().child(label))
            .child(icon("arrow-down").with_size(IconSize::Xs).flex_none())
            // Inert, it still takes the click, so the row behind it does not open the skill.
            .on_click(cx.listener(move |view, _, window, cx| {
                cx.stop_propagation();
                if !inert {
                    view.toggle_place_popover(&toggle, false, window, cx);
                }
            }))
            .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    if !inert {
                        view.toggle_place_popover(&key, false, window, cx);
                    }
                }
            }))
            .when(!inert, |button| {
                button.cursor_pointer().hover(move |style| style.bg(fill))
            })
            .into_any_element()
    }

    /// The open menu's rows for `skill` in `workspace`.
    pub(in crate::native_view) fn workspace_agents_menu(
        &self,
        popover: &PlacePopover,
        workspace: &Workspace,
        skill: &SkillId,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let folders = folders(&self.snapshot.agents, workspace, &self.snapshot.home);
        let targets = workspace.skills.get(skill);
        let uses = &workspace.dirs;
        let all = Item {
            id: "workspace-agents-all".to_owned(),
            checked: targets == Some(&WorkspaceTargets::AllAgents),
            logo: None,
            name: "All agents".to_owned(),
            tip: "Includes agents added later".to_owned(),
            next: Some(all_agents_toggled(targets, uses)),
            disabled: uses.is_empty(),
        };
        let rows = folders.iter().map(|folder| Item {
            id: format!("workspace-agents-dir-{}", folder.keys[0]),
            checked: held(targets, &folder.keys, uses),
            logo: Some(reader_logo(&folder.row.reader)),
            name: folder.row.name.clone(),
            tip: match folder.detail() {
                Some(readers) => format!("{}\nUsed by {readers}", folder.row.dir),
                None => folder.row.dir.clone(),
            },
            next: toggled(targets, &folder.keys, uses),
            disabled: false,
        });
        let separator = (!folders.is_empty()).then(|| menu::separator().into_any_element());
        let mut items = vec![self.menu_row(popover, &workspace.id, skill, all, window, cx)];
        items.extend(separator);
        items.extend(
            rows.map(|item| self.menu_row(popover, &workspace.id, skill, item, window, cx)),
        );
        v_flex()
            .min_w(px(MIN_WIDTH))
            .children(items)
            .into_any_element()
    }

    /// One checkbox row: Kit's base checkbox on the popover's focus for it, showing Kit's checkbox,
    /// the folder's avatar, and its name.
    fn menu_row(
        &self,
        popover: &PlacePopover,
        workspace: &WorkspaceId,
        skill: &SkillId,
        item: Item,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        // A blocked row keeps its focus, so a key still reaches the menu, and ignores presses.
        let inert = item.disabled || self.blocked();
        let highlight = menu::highlight(theme);
        let ring = Level::Overlay.fill(theme);
        let focus = popover.key(&item.id, cx);
        let (workspace, skill, next) = (workspace.clone(), skill.clone(), item.next);
        let press = cx.listener(move |view, _: &gpui_kit::ClickEvent, window, cx| {
            view.choose_folder(workspace.clone(), skill.clone(), next.clone(), window, cx);
        });
        let row = menu::row(
            MenuCheckbox::new(item.id.clone())
                .checked(item.checked)
                .disabled(item.disabled)
                .role(RoleOverride::Role(Role::MenuItemCheckBox))
                .accessibility_label(item.name.clone())
                .track_focus(&focus),
        )
        .when(item.disabled, |row| row.opacity(DISABLED_OPACITY))
        .when(!inert, |row| {
            row.cursor_pointer()
                .hover(move |style| style.bg(highlight))
                .on_change(move |_, event, window, cx| press(event, window, cx))
        })
        .child(
            Checkbox::new(format!("{}-tick", item.id))
                .checked(item.checked)
                .small()
                .indicator(),
        )
        .children(item.logo.map(|logo| AvatarStack::new([logo]).ring(ring)))
        .child(div().min_w_0().truncate().child(item.name));
        div()
            .id(format!("{}-row", item.id))
            .child(focus_ring(row, &focus, window, cx))
            .tooltip(tooltip(item.tip))
            .into_any_element()
    }

    /// Saves `next` for `skill` in `workspace`, or, where it would leave no folder, closes the
    /// menu and asks before removing the skill there.
    fn choose_folder(
        &mut self,
        workspace: WorkspaceId,
        skill: SkillId,
        next: Option<WorkspaceTargets>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.blocked() {
            return;
        }
        match next {
            Some(targets) => self.set_workspace_skill(workspace, skill, Some(targets), cx),
            None => {
                self.close_place_popover(window, cx);
                self.show_dialog(DialogState::RemoveFromWorkspace { workspace, skill });
                cx.notify();
            }
        }
    }
}
