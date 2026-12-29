//! The picker's Selected pane: a card per picked skill in pick order, with its agent pills in a
//! workspace, then Cancel and "Add <n>". A card's All pill holds the skill for every agent the
//! workspace uses; the others each tick a folder, whose directories tick together.

use super::selection::{Pills, Selection};
use super::{SkillPicker, add, edit};
use crate::dialogs::close;
use crate::logos::toggled_logo;
use crate::pages::workspace::targets::{NAME_SEPARATOR, offered_folders};
use crate::place::Resolved;
use crate::snapshot_query::Entry;
use crate::state::State;
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit};
use skillbinder_design::notice::warning_notice;
use skillbinder_design::section_header::section_header;
use skillbinder_design::toggle_chip::ToggleChip;
use skillbinder_design::tokens::{radius, space, text as style};
use skillbinder_proto::{SkillId, Workspace};

/// The Selected pane; the caller sets its width.
pub(super) fn view(s: &State, picker: &SkillPicker, place: &Resolved, k: &Kit) -> El {
    let mut no_agents = false;
    let cards: Vec<El> = match (&picker.selection, place) {
        (Selection::Workspace { cards, .. }, Resolved::Workspace(workspace)) => {
            let snapshot = &s.snapshot;
            let folders = offered_folders(&snapshot.agents, workspace, &snapshot.home);
            no_agents = folders.is_empty();
            let shown = cards.iter().map(|(skill, pills)| {
                let row = (!no_agents).then(|| pill_row(skill, pills, workspace, &folders, k));
                card(skill, row, pills.dirs.is_empty(), k)
            });
            shown.collect()
        }
        (selection, _) => {
            let skills = selection.skills().into_iter();
            skills.map(|skill| card(skill, None, false, k)).collect()
        }
    };
    let count = (!cards.is_empty()).then(|| {
        text(cards.len().to_string())
            .key("picker-count")
            .font(style::CAPTION)
            .color(k.c.text_muted)
    });
    let head = row()
        .w_full()
        .px(space::LG)
        .pt(space::LG)
        .child(section_header("picker-heading", "Selected", count, k));
    let no_agents = no_agents.then(|| {
        let notice = warning_notice("picker-no-agents", "You have no agents.", k);
        row().px(space::LG).pb(space::MD).child(notice)
    });
    let shown = match cards.is_empty() {
        true => col().w_full().grow(1.0).center().child(
            text("Nothing selected")
                .font(style::BODY_SM)
                .color(k.c.text_muted),
        ),
        false => col()
            .key("picker-cards")
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .scroll_edge_fade(space::XL)
            .child(
                col()
                    .w_full()
                    .padding(space::LG)
                    .gap(space::MD)
                    .children(cards),
            ),
    };
    col()
        .key("picker-selected")
        .min_h(0.0)
        .radius(radius::LG)
        .border(1.0, k.c.border_weak)
        .child(head)
        .child(shown)
        .children(no_agents)
        .child(footer(s, &picker.selection, k))
}

/// One picked skill: its slug and ×, then its `pills` and, with `none` ticked, why Add waits.
fn card(skill: &SkillId, pills: Option<El>, none: bool, k: &Kit) -> El {
    let id = skill.clone();
    let deselect = IconButton::new(k.glyph.close)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .label(format!("Deselect {skill}"))
        .help("Deselect")
        .on_press(move |s: &mut State| {
            edit(s, |selection, uses| selection.pick(id.clone(), uses));
        })
        .build(k)
        .key(format!("picker-deselect-{skill}"));
    let slug = text(skill.to_string())
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .truncate()
        .min_w(0.0)
        .grow(1.0);
    let head = row()
        .w_full()
        .gap(space::MD)
        .items_center()
        .child(slug)
        .child(deselect);
    let warning = none.then(|| warning_notice(format!("picker-pick-{skill}"), "Pick an agent", k));
    col()
        .key(format!("picker-selected-{skill}"))
        .w_full()
        .padding(space::LG)
        .gap(space::MD)
        .radius(radius::LG)
        .border(1.0, k.c.border_weak)
        .child(head)
        .children(pills)
        .children(warning)
}

/// The All pill, then a pill per folder, wrapping onto further lines.
fn pill_row(
    skill: &SkillId,
    pills: &Pills,
    workspace: &Workspace,
    folders: &[Entry],
    k: &Kit,
) -> El {
    let id = skill.clone();
    let ink = match pills.all {
        true => k.c.text_base,
        false => k.c.text_muted,
    };
    let all = ToggleChip::new(format!("picker-pill-{skill}-all"), pills.all)
        .dashed(true)
        .label("All")
        .help("Includes agents added later")
        .child(text("All").font(style::CAPTION).color(ink))
        .on_press(move |s: &mut State| {
            edit(s, |selection, uses| {
                selection.edit_pills(&id, |pills| pills.toggle_all(uses));
            });
        })
        .build(k);
    let each = folders.iter().map(|folder| {
        let (id, keys) = (skill.clone(), folder.keys.clone());
        let on = pills.ticked(&folder.keys);
        ToggleChip::new(format!("picker-pill-{skill}-{}", keys.join("+")), on)
            .dashed(true)
            .label(folder.row.name.as_str())
            .help(tooltip(folder, workspace))
            .child(toggled_logo(&folder.row.reader, on, k))
            .on_press(move |s: &mut State| {
                edit(s, |selection, uses| {
                    selection.edit_pills(&id, |pills| pills.toggle(&keys, uses));
                });
            })
            .build(k)
    });
    row()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(space::XS)
        .child(all)
        .children(each)
}

/// A pill's name, the agents that read its folder when the name does not say so, and its
/// directories, " · not used here yet" when the workspace uses none of them.
fn tooltip(folder: &Entry, workspace: &Workspace) -> String {
    let dirs = folder.keys.join(NAME_SEPARATOR);
    let used = folder.keys.iter().any(|dir| workspace.dirs.contains(dir));
    let dirs = match used {
        true => dirs,
        false => format!("{dirs} · not used here yet"),
    };
    let mut lines = vec![folder.row.name.clone()];
    lines.extend(folder.detail());
    lines.push(dirs);
    lines.join("\n")
}

/// Cancel, then "Add <n>", whose tooltip says why it is inactive.
fn footer(s: &State, selection: &Selection, k: &Kit) -> El {
    let label = match selection.skills().len() {
        0 => "Add".to_owned(),
        count => format!("Add {count}"),
    };
    let waits = selection.blocked();
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .on_press(close)
        .build(k)
        .key("picker-cancel");
    let mut adds = Button::new(label)
        .variant(ButtonVariant::Submit)
        .aria_disabled(waits.is_some() || s.gate.blocked(&s.snapshot))
        .on_press(add);
    if let Some(why) = waits {
        adds = adds.help(why);
    }
    row()
        .w_full()
        .padding(space::LG)
        .gap(space::MD)
        .border_sides([1.0, 0.0, 0.0, 0.0], k.c.border_base)
        .child(cancel)
        .child(adds.build(k).key("picker-add").grow(1.0))
}
