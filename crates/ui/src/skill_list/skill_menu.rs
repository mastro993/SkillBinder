//! A skill's menu, from a right-click on its row or tile: Active in the active preset, checked
//! while the preset holds it; Update while the skill has one, which opens its review; and Move to
//! folder, whose submenu checks the skill's folder. All are refused while anything blocks, and
//! Update without Git. Turning a skill on or off writes copies, so it runs as a blocking change;
//! filing it is the window's short work.

use super::item::key;
use crate::activity::{Activity, Landing};
use crate::dialogs::update_review;
use crate::pages::{Menu, close_menu, open_menu};
use crate::presets::resolved_active;
use crate::short_work;
use crate::skill_updates::has_update;
use crate::state::State;
use crate::strip::block;
use rune::{El, PointerPress, Tx};
use rune_kit::{Kit, MenuEntry, MenuItem, context_menu};
use skillbinder_design::icons::{FOLDER, REFRESH};
use skillbinder_proto::{FolderId, LibraryView, OrganizationChange, Skill, SkillId};

/// `drawn`, the skill's row or tile in `layout`, inside its menu.
pub(super) fn wrap(
    s: &State,
    skill: &Skill,
    layout: LibraryView,
    drawn: El,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let id = skill.id.clone();
    let opened = id.clone();
    let drawn = drawn.on_secondary_press(move |s: &mut State, at: PointerPress, _: &mut Tx| {
        let id = opened.clone();
        let moving = false;
        open_menu(s, Menu::Skill { id, at, moving });
    });
    let open = s.window.as_ref().and_then(|w| w.pages.menu.as_ref());
    let (at, moving) = match open {
        Some(Menu::Skill {
            id: open,
            at,
            moving,
        }) if open == &id => (Some(*at), *moving),
        _ => (None, false),
    };
    let library = s.snapshot.library.as_ref().map(|library| &library.library);
    let active = library.and_then(|l| resolved_active(&l.presets, &l.active_preset));
    let folders = library.map_or(&[][..], |library| &library.folders);
    let blocked = s.gate.blocked(&s.snapshot);
    let mut menu = context_menu(format!("skill-menu-{id}"), drawn, at);
    if let Some(preset) = active {
        let held = skill.presets.contains_key(&preset.id);
        let change = match held {
            true => OrganizationChange::RemoveFromPreset {
                id: preset.id.clone(),
                skills: vec![id.clone()],
            },
            false => OrganizationChange::AddToPreset {
                id: preset.id.clone(),
                skills: vec![id.clone()],
            },
        };
        let activity = Activity::Placing {
            skill: id.to_string(),
            place: preset.name.clone(),
            on: !held,
        };
        menu = menu.item(
            MenuItem::new(format!("Active in {}", preset.name))
                .key("toggle-active")
                .checked(held)
                .aria_disabled(blocked)
                .on_select(move |s: &mut State| {
                    close_menu(s);
                    let client = s.svc.client.clone();
                    let change = change.clone();
                    let saving = async move {
                        client.change_organization(change).await?;
                        Ok(Landing::default())
                    };
                    block(s, activity.clone(), saving, |_, _| {});
                }),
        );
    }
    let updates = has_update(&s.snapshot, &id);
    if updates {
        let (skill, opener) = (id.clone(), key(layout, &id));
        menu = menu.item(
            MenuItem::new("Update")
                .key("update-skill")
                .icon(&REFRESH)
                .aria_disabled(blocked || s.snapshot.bootstrap.git_version.is_none())
                .on_select(move |s: &mut State| {
                    close_menu(s);
                    update_review::open(s, skill.clone(), opener.clone());
                }),
        );
    }
    if active.is_some() || updates {
        menu = menu.separator();
    }
    let filed = skill.folder_id.as_ref();
    let none = MenuItem::new("None")
        .key("move-folder-none")
        .checked(filed.is_none())
        .on_select(move_to(&id, None));
    let mut entries = vec![MenuEntry::item(none), MenuEntry::Separator];
    entries.extend(folders.iter().map(|folder| {
        let item = MenuItem::new(folder.name.as_str())
            .key(format!("move-folder-{}", folder.id))
            .checked(filed == Some(&folder.id))
            .on_select(move_to(&id, Some(folder.id.clone())));
        MenuEntry::item(item)
    }));
    let unfolded = id.clone();
    menu.item(
        MenuItem::new("Move to folder")
            .key("move-to-folder")
            .icon(&FOLDER)
            .aria_disabled(folders.is_empty() || blocked)
            .submenu(entries, moving)
            .on_submenu(move |s: &mut State, open: bool| {
                let shown = s.window.as_mut().and_then(|w| w.pages.menu.as_mut());
                if let Some(Menu::Skill { id, moving, .. }) = shown
                    && id == &unfolded
                {
                    *moving = open;
                }
            }),
    )
    .on_close(close_menu)
    .build(k, layer)
}

/// Files `skill` in `folder`, or in none, as the window's short work.
fn move_to(skill: &SkillId, folder: Option<FolderId>) -> impl Fn(&mut State) + 'static {
    let skill = skill.clone();
    move |s: &mut State| {
        close_menu(s);
        let client = s.svc.client.clone();
        let change = OrganizationChange::MoveToFolder {
            skill: skill.clone(),
            folder: folder.clone(),
        };
        let filing = async move { client.change_organization(change).await };
        short_work::run(s, filing, |_, _| {});
    }
}
