//! Molecule. Logos as avatars in an overlapping stack: the first few as 18-point circles, the
//! rest as one `+N` circle, each ringed 2 points in the fill behind it so the stack reads as one;
//! the ring follows that fill while the nearest hover group around the stack is hovered.
//! A color logo sits on white, clipped to its circle; a monochrome logo or glyph sits on the
//! muted fill. The `+N` text is a label in the accessibility tree under the key `avatar-more`.

use crate::library::{AVATAR_OVERLAP, AVATAR_RING, AVATAR_SIZE};
use crate::logo::Logo;
use crate::tokens::{icon as glyph, radius, text as style};
use rune::{Color, El, el, text};
use rune_kit::Kit;

/// `logos` in a stack, the first `limit` as avatars and the rest as `+N`. `ring` is the fill
/// behind it, which each avatar's ring takes, and `hovered` the fill behind it while the nearest
/// hover group around it is hovered.
pub fn avatar_stack(logos: &[Logo], limit: usize, ring: Color, hovered: Color, k: &Kit) -> El {
    let ring = Ring {
        rest: ring,
        hovered,
    };
    let hidden = logos.len().saturating_sub(limit);
    let shown = logos.iter().take(limit).map(|&logo| avatar(logo, ring, k));
    let more = (hidden > 0).then(|| more(hidden, ring, k));
    let circles: Vec<El> = shown.chain(more).collect();
    let step = AVATAR_SIZE - AVATAR_OVERLAP;
    let width = match circles.len() {
        0 => 0.0,
        count => AVATAR_SIZE + step * (count - 1) as f32,
    };
    // Each circle is placed by hand, since the stack takes the room of its visible circles and
    // the rings take none.
    let placed = circles
        .into_iter()
        .enumerate()
        .map(|(index, circle)| circle.absolute(step * index as f32 - AVATAR_RING, -AVATAR_RING));
    el().w(width).h(AVATAR_SIZE).children(placed)
}

/// The fill behind the stack at rest and while its hover group is hovered.
#[derive(Clone, Copy)]
struct Ring {
    rest: Color,
    hovered: Color,
}

/// A circle a ring wider on every side than the visible one, ringed in the fill behind it.
fn ringed(ring: Ring) -> El {
    let side = AVATAR_SIZE + 2.0 * AVATAR_RING;
    el().size(side, side)
        .radius(radius::FULL)
        .border(AVATAR_RING, ring.rest)
        .group_border(ring.hovered)
        .center()
}

/// The avatar showing `logo`: a color logo on white, clipped to the circle, else the glyph in
/// the text color on the muted fill.
fn avatar(logo: Logo, ring: Ring, k: &Kit) -> El {
    match logo {
        Logo::Color(_) => ringed(ring)
            .fill(Color::WHITE)
            .clip_rounded(radius::FULL)
            .child(logo.el(AVATAR_SIZE, k.c.text_base, false).a11y_hidden()),
        Logo::Glyph(_) | Logo::Mono(_) => ringed(ring)
            .fill(k.c.hover)
            .child(logo.el(glyph::XS, k.c.text_base, false).a11y_hidden()),
    }
}

/// The `+N` circle after the shown avatars.
fn more(count: usize, ring: Ring, k: &Kit) -> El {
    let label = text(format!("+{count}"))
        .key("avatar-more")
        .font(style::MICRO)
        .color(k.c.text_base);
    ringed(ring).fill(k.c.hover).child(label)
}

#[cfg(test)]
mod tests {
    use super::avatar_stack;
    use crate::icons::{LAYERS, SQUARE_TERMINAL};
    use crate::library::{AVATAR_OVERLAP, AVATAR_SIZE};
    use crate::logo::Logo;
    use crate::testing::drawn;
    use rune::{Icon, row};
    use rune_kit::Kit;

    static BADGE: Icon = Icon::svg(
        "Badge",
        r##"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#D97757"/></svg>"##,
    );
    const LOGOS: [Logo; 2] = [Logo::Glyph(&LAYERS), Logo::Mono(&SQUARE_TERMINAL)];

    fn stacks(k: &Kit) -> rune::El {
        let ring = (k.c.page, k.c.hover);
        let six = [
            Logo::Color(&BADGE),
            LOGOS[0],
            LOGOS[1],
            LOGOS[0],
            LOGOS[1],
            LOGOS[0],
        ];
        row()
            .child(avatar_stack(&[], 4, ring.0, ring.1, k).key("none"))
            .child(avatar_stack(&LOGOS[..1], 4, ring.0, ring.1, k).key("one"))
            .child(avatar_stack(&six[..4], 4, ring.0, ring.1, k).key("four"))
            .child(avatar_stack(&six, 4, ring.0, ring.1, k).key("six"))
            .child(avatar_stack(&six, 3, ring.0, ring.1, k).key("fewer"))
    }

    #[test]
    fn a_stack_is_as_wide_as_its_circles_less_their_overlaps_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(stacks, dark);
            let width = |key: &str| {
                let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
                found.map(|e| (e.rect[2], e.rect[3]))
            };
            let step = AVATAR_SIZE - AVATAR_OVERLAP;
            assert_eq!(width("none"), Some((0.0, AVATAR_SIZE)));
            assert_eq!(width("one"), Some((AVATAR_SIZE, AVATAR_SIZE)));
            // Four circles, then four plus the `+N` circle.
            assert_eq!(width("four").map(|w| w.0), Some(AVATAR_SIZE + step * 3.0));
            assert_eq!(width("six").map(|w| w.0), Some(AVATAR_SIZE + step * 4.0));
            assert_eq!(width("fewer").map(|w| w.0), Some(AVATAR_SIZE + step * 3.0));
        }
    }

    #[test]
    fn a_stack_past_its_limit_shows_plus_the_rest_as_one_label() {
        for dark in [false, true] {
            let elements = drawn(stacks, dark);
            let more: Vec<_> = elements
                .iter()
                .filter(|e| e.key.as_deref() == Some("avatar-more"))
                .collect();
            let labels: Vec<_> = more.iter().map(|e| (e.text.as_deref(), e.role)).collect();
            assert_eq!(labels, [(Some("+2"), "text"), (Some("+3"), "text")]);
        }
    }

    #[test]
    fn a_color_logo_sits_on_white_and_a_mono_logo_on_the_muted_fill() {
        let dark = true;
        let k = crate::kit::kit(dark);
        let elements = drawn(stacks, dark);
        let fills: Vec<_> = elements
            .iter()
            .filter(|e| e.radius > 0.0 && e.border_color == Some(k.c.page))
            .filter_map(|e| e.effective_fill)
            .collect();
        assert!(fills.contains(&rune::Color::WHITE), "a color logo's white");
        assert!(fills.contains(&k.c.hover), "the muted fill");
    }
}
