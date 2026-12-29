//! The button a row or tile ends in that opens a surface under it, as Library's place trigger
//! and a workspace row's agents button do: filled while its surface is open or it is hovered.
//! Inert, it keeps its look and its focus.

use crate::place_popover::tile_group;
use crate::state::State;
use rune::{Color, El};
use rune_kit::Kit;
use rune_kit::headless::Button;
use skillbinder_proto::SkillId;

pub(crate) struct Opener {
    pub key: String,
    /// Its accessible name.
    pub label: String,
    pub open: bool,
    pub inert: bool,
    pub corners: f32,
    /// The skill of the grid tile it sits in; none in a row, or in a header.
    pub tile: Option<SkillId>,
}

/// The fill behind an opener's content at rest, which its avatars' rings take.
pub(crate) fn rest_fill(open: bool, k: &Kit) -> Color {
    match open {
        true => k.c.hover,
        false => k.c.page,
    }
}

impl Opener {
    /// The button showing `content`, which `press` opens or closes.
    pub(crate) fn build(self, content: El, press: impl Fn(&mut State) + 'static, k: &Kit) -> El {
        let button = Button::new(content)
            .label(self.label)
            .expanded(self.open)
            .aria_disabled(self.inert)
            .on_press(press);
        let fill = match self.open {
            true => k.c.hover,
            false => k.c.page.alpha(0.0),
        };
        let shown = button
            .build()
            .radius(self.corners)
            .fill(fill)
            .key(self.key)
            .shrink()
            .min_w(0.0);
        let shown = match self.inert {
            true => shown,
            false => shown.hover_fill(k.c.hover),
        };
        // The avatars' rings follow the nearest hover group: the button in a list row, whose
        // hover fill stops short of it, and the whole tile in a grid.
        match self.tile {
            Some(skill) => shown.hover_group_shared(tile_group(&skill)),
            None => shown.hover_group_pointer(),
        }
    }
}
