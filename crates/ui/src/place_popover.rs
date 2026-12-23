//! A skill's place trigger and its popover (ADR 0042, `docs/design/place-popover`, variant B).
//! The trigger shows where the skill is on: the logos of the agents the active preset holds it
//! for, then its workspaces, then a chevron; an inactive skill shows a dashed "+". Pressing it
//! opens the popover under it, which lists your agents as labeled pills and a block per
//! workspace. A pill press turns the skill on or off there as a blocking change, which the
//! progress strip shows. Tab stays inside the popover; Escape or a click outside closes it, and
//! focus returns to the trigger. Nothing presses while anything blocks.

mod sections;

use crate::logos::reader_logo;
use crate::pages::workspace::targets::NAME_SEPARATOR;
use crate::snapshot_query::SkillPlaces;
use crate::state::State;
use rune::{Cursor, El, el, icon, row};
use rune_kit::headless::Button;
use rune_kit::{FocusRingMetrics, Kit, Placement, popover};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{ARROW_DOWN, CODE_FOLDER, PLUS};
use skillbinder_design::library::{
    AVATAR_LIMIT, DASH, DASH_GAP, DASHED_INK, POPOVER_WIDTH, WORKSPACE_CHIP_MAX,
};
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::{icon as glyph, radius, space};
use skillbinder_proto::SkillId;

/// The key of `skill`'s place trigger.
pub(crate) fn trigger_key(skill: &SkillId) -> String {
    format!("place-{skill}")
}

/// The hover group a grid tile shares with its trigger, so the avatars' rings take the tile's
/// hover fill wherever the pointer is on the tile.
pub(crate) fn tile_group(skill: &SkillId) -> String {
    format!("tile-{skill}")
}

/// Where a trigger sits: the trailing edge of a list row or of a skill page's header, or a grid
/// tile's leading edge, which the popover lines up with, and whether the row is too narrow to
/// name a workspace.
#[derive(Clone, Copy)]
pub(crate) struct Fit {
    pub narrow: bool,
    pub grid: bool,
}

/// `places`' trigger, and its popover in `layer` while `open`. A `narrow` row counts the
/// workspaces in one chip.
pub(crate) fn trigger(
    s: &State,
    places: &SkillPlaces,
    open: bool,
    fit: Fit,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let Fit { narrow, grid } = fit;
    let skill = places.skill.clone();
    let blocked = s.gate.blocked(&s.snapshot);
    let (content, label) = match places.is_active() {
        true => (
            held(places, open, narrow, k),
            format!("Change where {skill} is on"),
        ),
        false => (turn_on(k), format!("Turn on {skill}")),
    };
    let mut button = Button::new(content).label(label).expanded(open);
    if !blocked {
        let toggled = skill.clone();
        button = button.on_press(move |s: &mut State| toggle(s, &toggled));
    }
    let ring = k
        .metrics
        .focus_ring
        .unwrap_or_else(|| FocusRingMetrics::kit(k));
    let fill = if open { k.c.hover } else { k.c.page.alpha(0.0) };
    // An active skill's area has 6-point corners; an inactive one's is the dashed circle.
    let corners = match places.is_active() {
        true => radius::SM,
        false => radius::FULL,
    };
    let shown = k
        .focus_ring(button.build(), ring.width, ring.offset)
        .radius(corners)
        .fill(fill)
        .cursor(if blocked {
            Cursor::Default
        } else {
            Cursor::Pointer
        })
        .key(trigger_key(&skill))
        .shrink()
        .min_w(0.0);
    let shown = match blocked {
        true => shown,
        false => shown.hover_fill(k.c.hover),
    };
    // The avatars' rings follow the nearest hover group: the trigger in a list row, whose hover
    // fill stops short of it, and the whole tile in a grid.
    let shown = match grid {
        true => shown.hover_group_shared(tile_group(&skill)),
        false => shown.hover_group_pointer(),
    };
    let shown = match places.is_active() {
        true => shown,
        false => shown.help("Turn on"),
    };
    if open {
        let surface = popover::raised(k, sections::view(s, places, k), radius::LG)
            .w(POPOVER_WIDTH)
            .key("place-popover")
            .role("dialog")
            .label(format!("Where {skill} is on"))
            .modal(true, close)
            .focus_return(trigger_key(&skill));
        let anchor = trigger_key(&skill);
        layer.push(popover::anchored(
            k,
            surface,
            &anchor,
            if grid {
                Placement::BottomStart
            } else {
                Placement::BottomEnd
            },
            space::XS,
        ));
    }
    shown
}

/// Opens `skill`'s popover, or closes it when it is open.
fn toggle(s: &mut State, skill: &SkillId) {
    if let Some(window) = &mut s.window {
        let open = &mut window.pages.popover;
        *open = match open.as_ref() == Some(skill) {
            true => None,
            false => Some(skill.clone()),
        };
    }
}

/// Closes the open popover, if one is.
pub(crate) fn close(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.pages.popover = None;
    }
}

/// An active skill's trigger, `open` or not: its agents' logos, its workspaces, and a chevron.
fn held(places: &SkillPlaces, open: bool, narrow: bool, k: &Kit) -> El {
    let skill = places.skill;
    let agents: Vec<_> = places.held_agents().collect();
    let logos: Vec<Logo> = agents
        .iter()
        .map(|entry| reader_logo(&entry.row.reader))
        .collect();
    let names = match places.all_agents() {
        true => "All agents".to_owned(),
        false => {
            let names: Vec<&str> = agents.iter().flat_map(|entry| entry.names()).collect();
            names.join(NAME_SEPARATOR)
        }
    };
    let tooltip = format!("Your agents\n{names}");
    let stack = (!logos.is_empty()).then(|| {
        // The fill behind the stack: the page, or the hover fill while the trigger is open or
        // its hover group is hovered.
        let rest = if open { k.c.hover } else { k.c.page };
        avatar_stack(&logos, AVATAR_LIMIT, rest, k.c.hover, k)
            .key(format!("place-agents-{skill}"))
            .help(tooltip)
    });
    let holding: Vec<_> = places.holding_workspaces().collect();
    let chip_ink = ChipTone::Outline.ink(k);
    let workspaces = match holding.as_slice() {
        [] => None,
        [place] if !narrow => {
            // The name gives way first when the trigger has less room than it needs.
            let name = ChipTone::Outline
                .label(place.workspace.name.as_str(), k)
                .truncate()
                .shrink()
                .min_w(0.0)
                .max_w(WORKSPACE_CHIP_MAX);
            let folder = icon(&CODE_FOLDER, glyph::SM).color(chip_ink);
            let tooltip = format!("{}\n{}", place.workspace.name, place.held_names());
            let chip = chip(ChipTone::Outline, [folder, name], k);
            Some(chip.shrink().min_w(0.0).help(tooltip))
        }
        places => {
            let lines: Vec<String> = places
                .iter()
                .map(|place| format!("{} · {}", place.workspace.name, place.held_names()))
                .collect();
            let folder = icon(&CODE_FOLDER, glyph::SM).color(chip_ink);
            let count = ChipTone::Outline.label(places.len().to_string(), k);
            Some(chip(ChipTone::Outline, [folder, count], k).help(lines.join("\n")))
        }
    };
    let workspaces = workspaces.map(|chip| chip.key(format!("place-workspaces-{skill}")));
    let divider = (stack.is_some() && workspaces.is_some())
        .then(|| el().w(1.0).h(glyph::SM).fill(k.c.border_base));
    row()
        .items_center()
        .gap(space::SM)
        .px(space::XS)
        .min_w(0.0)
        .min_h(space::CONTROL_SM)
        .children(stack)
        .children(divider)
        .children(workspaces)
        .child(icon(&ARROW_DOWN, glyph::SM).color(k.c.text_muted))
}

/// An inactive skill's trigger: a "+" in a dashed circle.
fn turn_on(k: &Kit) -> El {
    el().size(space::CONTROL_SM, space::CONTROL_SM)
        .radius(radius::FULL)
        .border(1.0, k.c.text_base.alpha(DASHED_INK))
        .border_dash(DASH, DASH_GAP)
        .center()
        .child(icon(&PLUS, glyph::SM).color(k.c.text_muted))
}

/// What a place's name reads in the strip and its toast.
fn place_name(entry: &crate::snapshot_query::Entry) -> String {
    match &entry.row.reader {
        crate::pages::library::copies::Reader::Universal(_) => entry.row.name.clone(),
        crate::pages::library::copies::Reader::Agent(_) => entry.readers.join(", "),
    }
}

#[cfg(test)]
mod tests;
