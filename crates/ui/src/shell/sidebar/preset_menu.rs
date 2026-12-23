//! A preset's menu: Rename, Clone, Color, and Icon; Move Up and Move Down; then Delete…, which
//! asks first. Default's menu holds only Clone, as the app never renames, recolors, re-icons,
//! moves, or deletes it.

use super::looks;
use super::menu::{self, MenuRow};
use super::presets::{self, start_color};
use crate::dialogs::delete_preset;
use crate::presets::glyph;
use crate::state::State;
use rune::{El, PointerPress, Tx};
use rune_kit::{Kit, MenuItem, context_menu};
use skillbinder_design::icons::{ARROW_DOWN, ARROW_UP, BOOK_COPY, DELETE, PENCIL_EDIT};
use skillbinder_proto::{Preset, PresetIcon, PresetId};
use std::collections::BTreeSet;

/// `row` inside the menu of `preset`, the one at `index` of the `len` presets after Default, or
/// Default itself without one.
pub(super) fn wrap(
    s: &State,
    preset: &Preset,
    index: Option<usize>,
    len: usize,
    row: El,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let menu_row = MenuRow::Preset(preset.id.clone());
    let start = start_color(preset, k);
    let opened = menu_row.clone();
    let row = row.on_secondary_press(move |s: &mut State, press: PointerPress, _: &mut Tx| {
        menu::open(s, opened.clone(), press, start);
    });
    let at = menu::opened_at(s, &menu_row);
    let shown = context_menu(format!("preset-menu-{}", preset.id), row, at).on_close(menu::close);
    if at.is_none() {
        return shown.build(k, layer);
    }
    let blocked = s.gate.blocked(&s.snapshot);
    let names = s.snapshot.library.iter().flat_map(|l| &l.library.presets);
    let copy = copy_name(&preset.name, names.map(|preset| preset.name.as_str()));
    let id = preset.id.clone();
    let clone = MenuItem::new("Clone")
        .key("preset-clone")
        .icon(&BOOK_COPY)
        .aria_disabled(blocked)
        .on_select(move |s: &mut State| presets::clone(s, id.clone(), copy.clone()));
    let Some(index) = index else {
        return shown.item(clone).build(k, layer);
    };
    let sub = menu::shown_sub(s);
    let (id, name) = (preset.id.clone(), preset.name.clone());
    let rename = MenuItem::new("Rename")
        .key("preset-rename")
        .icon(&PENCIL_EDIT)
        .aria_disabled(blocked)
        .on_select_tx(move |s: &mut State, tx: &mut Tx| presets::start_rename(s, &id, &name, tx));
    let choices: Vec<Option<PresetIcon>> = PresetIcon::ALL.map(Some).to_vec();
    let icon = looks::icon_item(
        s,
        glyph(preset.icon),
        &choices,
        Some(preset.icon),
        Vec::new(),
        sub,
        k,
    );
    let (up, down) = (preset.id.clone(), preset.id.clone());
    let id = preset.id.clone();
    shown
        .item(rename)
        .item(clone)
        .item(looks::color(s, preset.color, sub, k))
        .item(icon)
        .separator()
        .item(
            MenuItem::new("Move Up")
                .key("preset-move-up")
                .icon(&ARROW_UP)
                .aria_disabled(blocked || index == 0)
                .on_select(move |s: &mut State| step(s, &up, false)),
        )
        .item(
            MenuItem::new("Move Down")
                .key("preset-move-down")
                .icon(&ARROW_DOWN)
                .aria_disabled(blocked || index + 1 >= len)
                .on_select(move |s: &mut State| step(s, &down, true)),
        )
        .separator()
        .item(
            MenuItem::new("Delete…")
                .key("preset-delete")
                .icon(&DELETE)
                .danger(true)
                .aria_disabled(blocked)
                .on_select(move |s: &mut State| delete_preset::ask(s, id.clone())),
        )
        .build(k, layer)
}

/// Moves preset `id` one place up, or `down`, among the presets after Default.
fn step(s: &mut State, id: &PresetId, down: bool) {
    menu::close(s);
    let Some(library) = &s.snapshot.library else {
        return;
    };
    let mut order: Vec<PresetId> = presets::ordered(library)
        .1
        .iter()
        .map(|p| p.id.clone())
        .collect();
    let Some(at) = order.iter().position(|item| item == id) else {
        return;
    };
    let to = match down {
        true => at + 1,
        false => at.wrapping_sub(1),
    };
    if to < order.len() {
        order.swap(at, to);
        presets::save_order(s, order);
    }
}

/// The name the engine gives a clone of `source`: `Copy of <name>`, with the next number after
/// it while that name is taken, at most 100 characters.
pub(super) fn copy_name<'a>(source: &str, existing: impl Iterator<Item = &'a str>) -> String {
    let taken: BTreeSet<String> = existing.map(|name| name.trim().to_lowercase()).collect();
    let base = format!("Copy of {}", source.trim());
    (1u32..)
        .map(|suffix| {
            let tail = match suffix {
                1 => String::new(),
                suffix => format!(" {suffix}"),
            };
            let room = 100usize.saturating_sub(tail.chars().count());
            let stem: String = base.chars().take(room).collect();
            format!("{}{tail}", stem.trim_end())
        })
        .find(|candidate| !taken.contains(&candidate.to_lowercase()))
        .unwrap_or(base)
}
