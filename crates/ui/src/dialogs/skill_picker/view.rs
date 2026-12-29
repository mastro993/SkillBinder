//! The picker's frame: a window-sized dialog that reads "Add skill to" and its place's chip over
//! the library pane and the Selected pane, side by side. The kit's own header takes only plain
//! text, so the dialog draws its title line itself. A press outside does nothing.

use super::{SkillPicker, list, selected};
use crate::dialogs::close;
use crate::pages::library::copies::Reader;
use crate::pages::place::place_icon;
use crate::pages::workspace::targets::NAME_SEPARATOR;
use crate::place::Resolved;
use crate::presets::{active_preset, preset_chip};
use crate::state::State;
use rune::{El, el, row, text};
use rune_kit::{Dialog, IconButton, IconButtonVariant, Kit};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::dialog::{selected_width, window_sized};
use skillbinder_design::tokens::{icon as glyph, space, text as style};

/// The open picker in a window `window` wide and tall, nothing once its place is gone.
pub(in crate::dialogs) fn view(
    s: &State,
    picker: &SkillPicker,
    window: (f32, f32),
    k: &Kit,
    layer: &mut Vec<El>,
) {
    let Some(place) = Resolved::of(&s.snapshot, &picker.place) else {
        return;
    };
    let (width, height) = window_sized(window);
    let panes = row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(space::XL)
        .pb(space::XL)
        .gap(space::XL)
        .child(list::view(s, picker, &place, k))
        .child(selected::view(s, picker, &place, k).w(selected_width(width)));
    Dialog::new("skill-picker", format!("Add skill to {}", place.name()))
        .open(true)
        .header(false)
        .width(width)
        .height(height)
        .click_outside(false)
        .on_close(close)
        .focus_return(picker.opener)
        .child(head(s, &place, k))
        .child(panes)
        .build(k, layer);
}

/// "Add skill to", the place's chip, for your agents the preset the skills are saved to, and
/// the close button.
fn head(s: &State, place: &Resolved, k: &Kit) -> El {
    let word = |word: &str, font, ink| text(word).font(font).color(ink);
    let preset = match place {
        Resolved::Workspace(_) => None,
        Resolved::Agents { .. } => active_preset(&s.snapshot),
    };
    let close = IconButton::new(k.glyph.close)
        .variant(IconButtonVariant::Ghost)
        .label("Close")
        .on_press(close)
        .build(k)
        .key("picker-close");
    row()
        .w_full()
        .padding(space::XL)
        .gap(space::MD)
        .items_center()
        .child(word("Add skill", style::TITLE_MD, k.c.text_base))
        .child(word("to", style::BODY_MD, k.c.text_muted))
        .child(place_chip(s, place, k))
        .children(preset.map(|preset| preset_chip("picker-preset", preset, k)))
        .child(el().grow(1.0))
        .child(close)
}

/// The place's icon and name, its directory and Universal's agents as the tooltip.
fn place_chip(s: &State, place: &Resolved, k: &Kit) -> El {
    let path = place.path(&s.snapshot.home);
    let help = match place {
        Resolved::Agents { row, .. } => match &row.reader {
            Reader::Universal(names) => {
                format!("{path}\nUsed by {}", names.join(NAME_SEPARATOR))
            }
            Reader::Agent(_) => path,
        },
        Resolved::Workspace(_) => path,
    };
    let name = ChipTone::Outline.label(place.name(), k);
    let name = name.truncate().shrink().min_w(0.0);
    chip(
        ChipTone::Outline,
        [place_icon(s, place, glyph::SM, k), name],
        k,
    )
    .key("picker-place")
    .shrink()
    .min_w(0.0)
    .help(help)
}
