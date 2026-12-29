//! The Color and Icon submenus of a preset's or workspace's menu. Color lists None and the palette,
//! each leading with the layers glyph in that color, then Custom, whose picker shows beside it.
//! Icon is a grid of the glyphs, eight to a row, arrow keys moving between them. The current
//! choice is marked; picking another saves it and closes the menu. A Custom color saves each
//! time the picker commits one, and the menu stays open. While other work blocks a save, every
//! choice is disabled, as the menu's other items are.

use super::menu::{self, Look, MenuRow, Sub};
use crate::presets::{color_name, glyph, glyph_name, preset_ink, workspace_glyph};
use crate::state::State;
use rune::{El, FocusGroupAxis, Tx, col, el, icon, row};
use rune_kit::{ColorPicker, Hsv, IconButton, IconButtonVariant, Kit, MenuEntry, MenuItem};
use skillbinder_design::icons::{LAYERS, PAINT_BOARD};
use skillbinder_design::sidebar::{DOT_SIZE, ICON_CELL, ICON_COLUMNS};
use skillbinder_design::tokens::{icon as glyph_size, radius, space};
use skillbinder_proto::{PresetColor, PresetIcon, Rgb};

/// The Color item: None, the palette, then Custom with its picker.
pub(super) fn color(
    s: &State,
    current: Option<PresetColor>,
    sub: Option<Sub>,
    k: &Kit,
) -> MenuItem {
    let blocked = s.gate.blocked(&s.snapshot);
    let mut entries: Vec<MenuEntry> = std::iter::once(None)
        .chain(PresetColor::ALL.map(Some))
        .map(|color| {
            let name = color_name(color);
            MenuEntry::item(
                MenuItem::new(name)
                    .key(format!("color-{}", name.to_lowercase()))
                    .lead(swatch(color, k))
                    .checked(current == color)
                    .aria_disabled(blocked)
                    .on_select_tx(move |s: &mut State, tx: &mut Tx| {
                        menu::pick(s, Look::Color(color), tx);
                    }),
            )
        })
        .collect();
    let custom = matches!(current, Some(PresetColor::Custom(_)));
    let lead = match custom {
        true => swatch(current, k),
        false => ring(k),
    };
    let picker = ColorPicker::new(s.sidebar.custom.picked)
        .label("Custom color")
        // Its own save blocks other work, but not its next commit, which waits for it.
        .disabled(blocked && !s.sidebar.custom.saving)
        .swatches(PresetColor::ALL.map(|color| Hsv::from_color(preset_ink(Some(color), k))))
        .on_change(|s: &mut State, hsv, _: &mut Tx| s.sidebar.custom.picked = hsv)
        .on_commit(commit)
        .hex_field(&s.sidebar.custom.hex, |s: &mut State| {
            &mut s.sidebar.custom.hex
        })
        .build(k)
        .key("custom-color");
    entries.push(MenuEntry::Separator);
    entries.push(MenuEntry::item(
        MenuItem::new("Custom")
            .key("color-custom")
            .lead(lead)
            .checked(custom)
            .submenu(
                vec![MenuEntry::Custom(col().padding(space::MD).child(picker))],
                sub == Some(Sub::Custom),
            )
            .on_submenu(|s: &mut State, open| menu::show_sub(s, Sub::Custom, open)),
    ));
    MenuItem::new("Color")
        .key("menu-color")
        .icon(&PAINT_BOARD)
        .submenu(entries, matches!(sub, Some(Sub::Color | Sub::Custom)))
        .on_submenu(|s: &mut State, open| menu::show_sub(s, Sub::Color, open))
}

/// The Icon item: the grid of `choices`, `current` marked, then `more` under it. It leads with
/// the current glyph.
pub(super) fn icon_item(
    s: &State,
    lead: &'static rune::Icon,
    choices: &[Option<PresetIcon>],
    current: Option<PresetIcon>,
    more: Vec<MenuEntry>,
    sub: Option<Sub>,
    k: &Kit,
) -> MenuItem {
    let blocked = s.gate.blocked(&s.snapshot);
    let cells = choices.iter().map(|&choice| {
        let (art, name) = match choice {
            Some(choice) => (glyph(choice), glyph_name(choice)),
            None => (workspace_glyph(None), "Folder"),
        };
        IconButton::new(art)
            .variant(IconButtonVariant::GhostMuted)
            .side(ICON_CELL)
            .label(name)
            .help(name)
            .pressed(choice == current)
            .aria_disabled(blocked)
            .on_press(move |s: &mut State, tx: &mut Tx| menu::pick(s, Look::Icon(choice), tx))
            .build(k)
            .key(format!("icon-{}", name.to_lowercase().replace(' ', "-")))
    });
    let mut rows = Vec::new();
    let mut cells = cells.peekable();
    while cells.peek().is_some() {
        rows.push(
            row()
                .gap(space::XXS)
                .children(cells.by_ref().take(ICON_COLUMNS)),
        );
    }
    let grid = col()
        .key("icon-grid")
        .role("toolbar")
        .label("Icons")
        .focus_group()
        .focus_group_axis(FocusGroupAxis::Both)
        .padding(space::MD)
        .gap(space::XXS)
        .children(rows);
    let entries = std::iter::once(MenuEntry::Custom(grid))
        .chain(more)
        .collect();
    MenuItem::new("Icon")
        .key("menu-icon")
        .icon(lead)
        .submenu(entries, sub == Some(Sub::Icon))
        .on_submenu(|s: &mut State, open| menu::show_sub(s, Sub::Icon, open))
}

/// The layers glyph in `color`, or in the menu's ink for none.
fn swatch(color: Option<PresetColor>, k: &Kit) -> El {
    icon(&LAYERS, glyph_size::MD).color(preset_ink(color, k))
}

/// An empty ring, for a custom color not picked yet.
fn ring(k: &Kit) -> El {
    row().size(glyph_size::MD, glyph_size::MD).center().child(
        el().size(DOT_SIZE, DOT_SIZE)
            .radius(radius::FULL)
            .border(1.0, k.c.text_muted),
    )
}

/// The picker committed `hsv`: the row takes it as its custom color. A commit that comes while
/// an earlier one saves waits, and the newest waiting one saves once that lands, so the stored
/// color ends as the picker shows it.
fn commit(s: &mut State, hsv: Hsv, _: &mut Tx) {
    s.sidebar.custom.picked = hsv;
    let [red, green, blue] = hsv.to_srgb8();
    let color = Some(PresetColor::Custom(Rgb::from_rgb(red, green, blue)));
    let row = s
        .window
        .as_ref()
        .and_then(|w| w.sidebar.menu.as_ref())
        .map(|m| m.row.clone());
    let Some(row) = row else {
        return;
    };
    match s.sidebar.custom.saving {
        true => s.sidebar.custom.waiting = Some((row, color)),
        false => save_custom(s, &row, color),
    }
}

fn save_custom(s: &mut State, row: &MenuRow, color: Option<PresetColor>) {
    s.sidebar.custom.saving = menu::apply(s, row, Look::Color(color), custom_saved);
}

fn custom_saved(s: &mut State) {
    s.sidebar.custom.saving = false;
    if let Some((row, color)) = s.sidebar.custom.waiting.take() {
        save_custom(s, &row, color);
    }
}
