//! The glyphs rune-kit's components draw, as the app's retained Hugeicons artwork (ADR 0045), so
//! no kit-drawn glyph shows. The eye glyphs stay rune-kit's: only a password field draws them,
//! and the app has none.

use crate::icons::{ARROW_DOWN, ARROW_RIGHT, ARROW_UP, CANCEL, COPY, LOCK, MINUS, SEARCH, TICK};
use rune_kit::Glyphs;

/// `base`'s glyphs, each drawn as its Hugeicons artwork.
pub fn glyphs(base: Glyphs) -> Glyphs {
    let Glyphs {
        check: _,
        check_small: _,
        chevron_down: _,
        chevron_up: _,
        caret_right: _,
        triangle_down: _,
        triangle_right: _,
        close: _,
        clear: _,
        copy: _,
        search: _,
        lock: _,
        eye,
        eye_off,
        circle_x: _,
        dash: _,
    } = base;
    Glyphs {
        check: &TICK,
        check_small: &TICK,
        chevron_down: &ARROW_DOWN,
        chevron_up: &ARROW_UP,
        caret_right: &ARROW_RIGHT,
        triangle_down: &ARROW_DOWN,
        triangle_right: &ARROW_RIGHT,
        close: &CANCEL,
        clear: &CANCEL,
        copy: &COPY,
        search: &SEARCH,
        lock: &LOCK,
        eye,
        eye_off,
        circle_x: &CANCEL,
        dash: &MINUS,
    }
}

#[cfg(test)]
mod tests {
    use crate::kit::kit;

    #[test]
    fn the_kit_draws_hugeicons_artwork() {
        let g = kit(false).glyph;
        let drawn = [
            g.check,
            g.check_small,
            g.chevron_down,
            g.chevron_up,
            g.caret_right,
            g.triangle_down,
            g.triangle_right,
            g.close,
            g.clear,
            g.copy,
            g.search,
            g.lock,
            g.circle_x,
            g.dash,
        ];
        for icon in drawn {
            assert!(
                icon.name.ends_with("Icon"),
                "{} is not Hugeicons",
                icon.name
            );
            assert!(icon.view_box().is_some(), "{} has no view box", icon.name);
        }
        assert_eq!(g.close.name, "Cancel01Icon");
    }
}
