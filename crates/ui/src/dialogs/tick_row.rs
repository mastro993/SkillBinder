//! A row of a list the user ticks skills in, as the Import skills dialog's and the skill
//! picker's: its checkbox, its lines, and a press anywhere on it, which does what the checkbox
//! does. The checkbox is what the keyboard and assistive technology reach.

use crate::state::State;
use rune::{Cursor, El, row};
use rune_kit::Kit;
use skillbinder_design::library::{ROW_GAP, ROW_PADDING_X, ROW_PADDING_Y};
use skillbinder_design::tokens::opacity;

/// The row holding `parts`, which `press` ticks; without one it is dimmed and takes no press.
pub(super) fn tick_row(
    parts: impl IntoIterator<Item = El>,
    press: Option<impl Fn(&mut State) + 'static>,
    k: &Kit,
) -> El {
    let drawn = row()
        .w_full()
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_start()
        .children(parts);
    match press {
        None => drawn.opacity(opacity::INACTIVE),
        Some(press) => drawn
            .cursor(Cursor::Pointer)
            .hover_fill(k.c.hover)
            .on_press(press),
    }
}
