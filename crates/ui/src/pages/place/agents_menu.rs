//! A workspace row's agents button and its menu. The button shows the logos of the folders that
//! hold the skill, whose tooltip names them once some are hidden, and a chevron. Its menu lists All agents, then
//! a checkbox item per folder the workspace uses. Each change saves at once and the menu stays
//! open; unticking the last folder closes it and asks before removing the skill.

use super::Listing;
use crate::dialogs::remove_from_workspace;
use crate::logos::reader_logo;
use crate::pages::workspace::targets::{
    NAME_SEPARATOR, all_agents_toggled, held, held_folders, targets_label, toggled,
};
use crate::pages::{Menu, close_menu, open_menu};
use crate::short_work;
use crate::skill_list::opener::{Opener, rest_fill};
use crate::snapshot_query::Entry;
use crate::state::State;
use rune::{El, icon, row};
use rune_kit::{Kit, Menu as KitMenu, MenuItem, Placement};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::icons::ARROW_DOWN;
use skillbinder_design::library::AVATAR_LIMIT;
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::{icon as glyph, radius, space};
use skillbinder_proto::{LibraryView, SkillId, Workspace, WorkspaceId, WorkspaceTargets};

/// `skill`'s agents button in `workspace`, and its menu in `layer` while open.
pub(super) fn view(
    listing: &Listing,
    workspace: &Workspace,
    skill: &SkillId,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let none = WorkspaceTargets::Dirs(Default::default());
    let targets = workspace.skills.get(skill).unwrap_or(&none);
    let window = listing.s.window.as_ref();
    let menu = window.and_then(|window| window.pages.menu.as_ref());
    let open = matches!(menu, Some(Menu::Agents { skill: open, .. }) if open == skill);
    let holding = held_folders(targets, &listing.folders, &workspace.dirs);
    let logos: Vec<Logo> = holding
        .iter()
        .map(|folder| reader_logo(&folder.row.reader))
        .collect();
    let names = (logos.len() > AVATAR_LIMIT).then(|| {
        let names = holding.iter().map(|folder| folder.row.name.as_str());
        names.collect::<Vec<_>>().join(NAME_SEPARATOR)
    });
    let stack = (!logos.is_empty()).then(|| {
        let stack = avatar_stack(&logos, AVATAR_LIMIT, rest_fill(open, k), k.c.hover, k)
            .key(format!("workspace-agents-logos-{skill}"));
        match names {
            Some(names) => stack.help(names),
            None => stack,
        }
    });
    let content = row()
        .items_center()
        .gap(space::SM)
        .px(space::XS)
        .min_h(space::CONTROL_SM)
        .children(stack)
        .child(icon(&ARROW_DOWN, glyph::SM).color(k.c.text_muted));
    let opener = Opener {
        key: format!("workspace-agents-{skill}"),
        label: format!("Agents: {}", targets_label(targets, &holding)),
        open,
        inert: listing.inert(),
        corners: radius::SM,
        tile: (listing.fit.layout == LibraryView::Grid).then(|| skill.clone()),
    };
    let opens = (workspace.id.clone(), skill.clone());
    let button = opener.build(
        content,
        move |s| {
            let (workspace, skill) = opens.clone();
            open_menu(s, Menu::Agents { workspace, skill });
        },
        k,
    );
    let uses = &workspace.dirs;
    let all = MenuItem::new("All agents")
        .key("workspace-agents-all")
        .help("Includes agents added later")
        .checked(targets == &WorkspaceTargets::AllAgents)
        .aria_disabled(uses.is_empty())
        .on_select(save(
            workspace,
            skill,
            Some(all_agents_toggled(targets, uses)),
        ));
    let mut shown = KitMenu::new(format!("workspace-agents-menu-{skill}"))
        .trigger(button)
        .open(open)
        .placement(Placement::BottomEnd)
        .item(all);
    if !listing.folders.is_empty() {
        shown = shown.separator();
    }
    for folder in &listing.folders {
        let next = toggled(Some(targets), &folder.keys, uses);
        let item = MenuItem::new(folder.row.name.as_str())
            .key(format!("workspace-agents-dir-{}", folder.keys[0]))
            .lead(reader_logo(&folder.row.reader).el(glyph::SM, k.c.text_base, false))
            .help(tooltip(folder))
            .checked(held(Some(targets), &folder.keys, uses))
            .on_select(save(workspace, skill, next));
        shown = shown.item(item);
    }
    shown.on_close(close_menu).build(k, layer)
}

/// The folder's directory, and who reads it when its name does not say.
fn tooltip(folder: &Entry) -> String {
    let dir = &folder.row.dir;
    match folder.detail() {
        Some(readers) => format!("{dir}\nUsed by {readers}"),
        None => dir.clone(),
    }
}

/// Saves `next` for `skill` in `workspace` as the window's short work, the menu staying open. No
/// folder left closes the menu and asks before removing the skill there.
fn save(
    workspace: &Workspace,
    skill: &SkillId,
    next: Option<WorkspaceTargets>,
) -> impl Fn(&mut State) + 'static {
    let (id, skill): (WorkspaceId, SkillId) = (workspace.id.clone(), skill.clone());
    move |s: &mut State| {
        if s.gate.blocked(&s.snapshot) {
            return;
        }
        let (id, skill) = (id.clone(), skill.clone());
        if next.is_none() {
            close_menu(s);
            remove_from_workspace::ask(s, id, skill);
            return;
        }
        let (client, next) = (s.svc.client.clone(), next.clone());
        let saving = async move { client.set_workspace_skill(id, skill, next).await };
        short_work::run(s, saving, |_, _| {});
    }
}
