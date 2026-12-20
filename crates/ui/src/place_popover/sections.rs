//! What the place popover lists: "Your agents" with the active preset's chip, a labeled pill per
//! directory your agents read, then "Workspaces", a block per workspace in sidebar order with a
//! pill per directory it offers. A pill is on while the skill is held there; pressing it saves
//! the toggled targets as a blocking change. A workspace whose folder is missing is inert.

use super::place_name;
use crate::activity::{Activity, Landing};
use crate::logos::reader_logo;
use crate::pages::library::copies::Reader;
use crate::presets::{preset_ink, resolved_active};
use crate::snapshot_query::{Entry, Held, SkillPlaces, WorkspacePlace};
use crate::state::State;
use crate::strip::block;
use rune::{El, ScrollSpec, col, el, icon, row, text};
use rune_kit::Kit;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::CODE_FOLDER;
use skillbinder_design::library::POPOVER_LIST_MAX_HEIGHT;
use skillbinder_design::section_header::section_header;
use skillbinder_design::toggle_chip::ToggleChip;
use skillbinder_design::tokens::{icon as glyph, opacity, radius, space, text as style};
use skillbinder_proto::{AppResult, OrganizationChange};
use std::future::Future;

pub(super) fn view(s: &State, places: &SkillPlaces, k: &Kit) -> El {
    let blocked = s.gate.blocked(&s.snapshot);
    let library = s.snapshot.library.as_ref();
    let preset = library.and_then(|library| {
        let library = &library.library;
        resolved_active(&library.presets, &library.active_preset)
    });
    let preset_chip = preset.map(|preset| {
        let dot = el()
            .size(space::SM, space::SM)
            .radius(radius::FULL)
            .fill(preset_ink(preset.color, k));
        let name = ChipTone::Outline.label(preset.name.as_str(), k);
        chip(ChipTone::Outline, [dot, name], k)
            .key("place-preset")
            .help(format!("Saved to {}", preset.name))
    });
    let skill = places.skill;
    let agents = places.agents.iter().map(|held| {
        let save = preset.map(|preset| {
            let change = OrganizationChange::SetTargets {
                id: preset.id.clone(),
                skill: skill.clone(),
                targets: places.toggled(held.entry),
            };
            let client = s.svc.client.clone();
            move || {
                let (client, change) = (client.clone(), change.clone());
                async move { client.change_organization(change).await.map(drop) }
            }
        });
        let place = place_name(held.entry);
        let key = match &held.entry.row.reader {
            Reader::Universal(_) => "place-agents-universal".to_owned(),
            Reader::Agent(id) => format!("place-agent-{id}"),
        };
        pill(
            key,
            held,
            place,
            save,
            blocked || preset.is_none(),
            places,
            k,
        )
    });
    let agents: Vec<El> = agents.collect();
    let agents = match agents.is_empty() {
        true => text("You have no agents")
            .key("no-agents")
            .font(style::CAPTION_SM)
            .color(k.c.text_muted),
        false => row().w_full().flex_wrap().gap(space::XS).children(agents),
    };
    let mut list = col()
        .key("place-workspaces")
        .w_full()
        .max_h(POPOVER_LIST_MAX_HEIGHT)
        .gap(space::SM)
        .scroll(ScrollSpec::default());
    for (index, place) in places.workspaces.iter().enumerate() {
        if index > 0 {
            list = list.child(el().w_full().h(1.0).fill(k.c.border_muted));
        }
        list = list.child(block_of(s, places, place, blocked, k));
    }
    let agents = col()
        .w_full()
        .padding(space::MD)
        .gap(space::SM)
        .child(section_header(
            "agents-label",
            "Your agents",
            preset_chip,
            k,
        ))
        .child(agents);
    // The Workspaces section shows while any workspace exists.
    match places.workspaces.is_empty() {
        true => agents,
        false => agents
            .child(el().w_full().h(1.0).fill(k.c.border_muted))
            .child(section_header("workspaces-label", "Workspaces", None, k))
            .child(list),
    }
}

/// A workspace's block: its name and why it offers what it does, then its pills.
fn block_of(s: &State, places: &SkillPlaces, place: &WorkspacePlace, blocked: bool, k: &Kit) -> El {
    let workspace = place.workspace;
    let missing = place.missing();
    let status = match (missing, place.uses_none()) {
        (true, _) => Some("Folder missing"),
        (false, true) => Some("No agents yet"),
        (false, false) => None,
    };
    let status = status.map(|status| {
        text(status)
            .key(format!("status-{}", workspace.id))
            .font(style::CAPTION_SM)
            .color(k.c.text_muted)
    });
    let pills = place.entries.iter().map(|held| {
        let targets = place.toggled(held.entry);
        let (client, id, skill) = (
            s.svc.client.clone(),
            workspace.id.clone(),
            places.skill.clone(),
        );
        let save = move || {
            let (client, id, skill, targets) =
                (client.clone(), id.clone(), skill.clone(), targets.clone());
            async move { client.set_workspace_skill(id, skill, targets).await }
        };
        let key = format!("place-ws-{}-{}", workspace.id, held.entry.keys.join("+"));
        let named = format!("{} in {}", place_name(held.entry), workspace.name);
        pill(key, held, named, Some(save), blocked || missing, places, k)
    });
    let head = row()
        .w_full()
        .gap(space::SM)
        .items_center()
        .child(icon(&CODE_FOLDER, glyph::SM).color(k.c.text_muted))
        .child(
            text(workspace.name.as_str())
                .font(style::BODY_SM)
                .color(k.c.text_base)
                .truncate()
                .min_w(0.0),
        )
        .child(el().grow(1.0))
        .children(status);
    let block = col()
        .key(format!("place-ws-{}", workspace.id))
        .w_full()
        .gap(space::XS)
        .child(head)
        .child(row().w_full().flex_wrap().gap(space::XS).children(pills));
    match missing {
        true => block
            .opacity(opacity::DISABLED)
            .help("The workspace folder is missing."),
        false => block,
    }
}

/// A labeled pill toggling `held`'s directory: its logo and label, muted and gray while off.
/// Pressing it runs `save` as a blocking change named by `place`, unless it is `inert`.
fn pill<F, W>(
    key: String,
    held: &Held,
    place: String,
    save: Option<F>,
    inert: bool,
    places: &SkillPlaces,
    k: &Kit,
) -> El
where
    F: Fn() -> W + 'static,
    W: Future<Output = AppResult<()>> + Send + 'static,
{
    let entry: &Entry = held.entry;
    let on = held.held;
    let ink = if on { k.c.text_base } else { k.c.text_muted };
    let logo = reader_logo(&entry.row.reader);
    let mark = logo.el(glyph::MD, ink, !on);
    let mark = match !on && logo.is_color() {
        true => mark.opacity(opacity::INACTIVE),
        false => mark,
    };
    let label = text(entry.label()).font(style::CAPTION).color(ink);
    let mut chip = ToggleChip::new(key, on)
        .dashed(true)
        .inert(inert)
        .label(place_name(entry))
        .child(mark)
        .child(label);
    if let Some(detail) = entry.detail() {
        chip = chip.help(detail);
    }
    if let Some(save) = save.filter(|_| !inert) {
        let activity = Activity::Placing {
            skill: places.skill.to_string(),
            place,
            on: !on,
        };
        chip = chip.on_press(move |s: &mut State| {
            let saving = save();
            let landing = async move { saving.await.map(|()| Landing::default()) };
            block(s, activity.clone(), landing, |_, _| {});
        });
    }
    chip.build(k)
}
