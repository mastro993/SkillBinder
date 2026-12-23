//! The button a row or tile ends in that opens a surface under it, as Library's place trigger
//! and a workspace row's agents button do: filled while its surface is open or it is hovered.
//! Inert, it keeps its look and focus, and takes the press so the tile behind it opens nothing.

use crate::place_popover::tile_group;
use crate::state::State;
use rune::{Color, Cursor, El};
use rune_kit::headless::Button;
use rune_kit::{FocusRingMetrics, Kit};
use skillbinder_proto::SkillId;

pub(crate) struct Opener {
    pub key: String,
    /// Its accessible name.
    pub label: String,
    pub open: bool,
    pub inert: bool,
    /// The radius of its corners.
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
        let inert = self.inert;
        let button = Button::new(content)
            .label(self.label)
            .expanded(self.open)
            .aria_disabled(inert)
            .aria_disabled_pressable(true)
            .on_press(move |s: &mut State| {
                if !inert {
                    press(s);
                }
            });
        let ring = k
            .metrics
            .focus_ring
            .unwrap_or_else(|| FocusRingMetrics::kit(k));
        let fill = match self.open {
            true => k.c.hover,
            false => k.c.page.alpha(0.0),
        };
        let shown = k
            .focus_ring(button.build(), ring.width, ring.offset)
            .radius(self.corners)
            .fill(fill)
            .cursor(match inert {
                true => Cursor::Default,
                false => Cursor::Pointer,
            })
            .key(self.key)
            .shrink()
            .min_w(0.0);
        let shown = match inert {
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
