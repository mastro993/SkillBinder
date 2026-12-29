//! Atom. A small fully rounded tag in `caption-sm`: neutral by default, `accent-soft` when it
//! marks a highlighted state, outlined on the page fill for a place something is saved to.
//! [`crate::toggle_chip::ToggleChip`] is the chip a press turns on and off.

use crate::kit::Extra;
use crate::tokens::{radius, space, text as style};
use rune::{Color, El, row, text};
use rune_kit::Kit;

/// How a chip is filled (`DESIGN.md` § Components).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipTone {
    /// `muted` fill and `muted-foreground` text, such as a skill's folder.
    Neutral,
    /// The page fill inside a `border` outline, such as the preset a skill is saved to.
    Outline,
    /// `accent-soft`: a highlighted state, such as a skill marked New.
    Accent,
}

impl ChipTone {
    /// The fill behind the chip's content.
    pub(crate) fn fill(self, k: &Kit) -> Color {
        match self {
            Self::Neutral => k.c.hover,
            Self::Outline => k.c.page,
            Self::Accent => k.ext::<Extra>().accent_soft,
        }
    }

    /// The color of the chip's text and glyphs, for the content the caller draws.
    pub fn ink(self, k: &Kit) -> Color {
        match self {
            Self::Neutral => k.c.text_muted,
            Self::Outline => k.c.text_base,
            Self::Accent => k.ext::<Extra>().accent_soft_foreground,
        }
    }

    /// A `caption-sm` label in the tone's ink, for a chip's content.
    pub fn label(self, label: impl Into<String>, k: &Kit) -> El {
        text(label.into())
            .font(style::CAPTION_SM)
            .color(self.ink(k))
    }
}

/// A chip around `children`, in order: a label, optionally after a glyph or a dot.
pub fn chip(tone: ChipTone, children: impl IntoIterator<Item = El>, k: &Kit) -> El {
    let shown = row()
        .items_center()
        .gap(space::XS)
        .px(space::MD)
        .py(space::XXS)
        .radius(radius::FULL)
        .fill(tone.fill(k))
        .children(children);
    match tone {
        ChipTone::Outline => shown.border(1.0, k.c.border_base),
        ChipTone::Neutral | ChipTone::Accent => shown,
    }
}

#[cfg(test)]
mod tests {
    use super::{ChipTone, chip};
    use crate::kit::{Extra, kit};
    use crate::testing::drawn;
    use rune::El;
    use rune_kit::Kit;

    const TONES: [ChipTone; 3] = [ChipTone::Neutral, ChipTone::Outline, ChipTone::Accent];

    fn all(k: &Kit) -> El {
        let chips = TONES.map(|tone| {
            let key = format!("{tone:?}");
            chip(
                tone,
                [tone.label("frontend", k).key(format!("{key}-text"))],
                k,
            )
            .key(key)
        });
        rune::row().children(chips)
    }

    #[test]
    fn each_tone_fills_outlines_and_inks_as_specified_in_both_modes() {
        for dark in [false, true] {
            let k = kit(dark);
            let elements = drawn(all, dark);
            let find = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key));
            let fill = |tone: ChipTone| find(&format!("{tone:?}")).and_then(|e| e.effective_fill);
            assert_eq!(fill(ChipTone::Neutral), Some(k.c.hover));
            assert_eq!(fill(ChipTone::Outline), Some(k.c.page));
            assert_eq!(fill(ChipTone::Accent), Some(k.ext::<Extra>().accent_soft));
            for tone in TONES {
                let chip = find(&format!("{tone:?}"));
                assert!(chip.is_some_and(|e| e.radius > 0.0), "{tone:?} is rounded");
                let outlined = chip.is_some_and(|e| e.border_color.is_some());
                assert_eq!(outlined, tone == ChipTone::Outline, "{tone:?}");
                let ink = find(&format!("{tone:?}-text")).and_then(|e| e.text_color);
                assert_eq!(ink, Some(tone.ink(&k)), "{tone:?} text");
            }
        }
    }

    #[test]
    fn a_chip_reads_its_label() {
        let elements = drawn(all, false);
        let shown = elements
            .iter()
            .filter(|e| e.text.as_deref() == Some("frontend"));
        assert_eq!(shown.count(), TONES.len());
    }
}
