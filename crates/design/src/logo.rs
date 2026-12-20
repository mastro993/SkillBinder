//! Atom. What an avatar or a pill draws for an agent or a skill directory: a retained glyph, an
//! agent's monochrome logo, or its full-color logo. The app picks an agent's logo; this draws it.

use rune::{Color, El, Icon, icon};

/// A logo's artwork and how it is inked.
#[derive(Clone, Copy, Debug)]
pub enum Logo {
    /// A retained Hugeicons glyph, drawn in the tint.
    Glyph(&'static Icon),
    /// A monochrome logo, drawn in the tint.
    Mono(&'static Icon),
    /// A full-color logo, drawn in its own colors.
    Color(&'static Icon),
}

/// Two logos are equal when they are the same kind of ink on the same artwork: an icon has no
/// equality of its own, so artwork is compared by identity.
impl PartialEq for Logo {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Glyph(a), Self::Glyph(b))
            | (Self::Mono(a), Self::Mono(b))
            | (Self::Color(a), Self::Color(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

impl Eq for Logo {}

impl Logo {
    /// Whether the logo keeps its own colors.
    pub fn is_color(self) -> bool {
        matches!(self, Self::Color(_))
    }

    /// The logo `size` points square: a glyph or monochrome logo in `tint`; a color logo in its
    /// own colors, or in grayscale when `gray`.
    pub fn el(self, size: f32, tint: Color, gray: bool) -> El {
        match self {
            Self::Glyph(art) | Self::Mono(art) => icon(art, size).color(tint),
            Self::Color(art) if gray => icon(art, size).grayscale(1.0),
            Self::Color(art) => icon(art, size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Logo;
    use crate::icons::{LAYERS, SQUARE_TERMINAL};
    use crate::testing::drawn;
    use rune::Icon;

    static BADGE: Icon = Icon::svg(
        "Badge",
        r##"<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#D97757"/></svg>"##,
    );

    #[test]
    fn a_logo_is_its_artwork_and_how_it_is_inked() {
        assert_eq!(Logo::Glyph(&LAYERS), Logo::Glyph(&LAYERS));
        assert_ne!(Logo::Glyph(&LAYERS), Logo::Mono(&LAYERS));
        assert_ne!(Logo::Mono(&LAYERS), Logo::Mono(&SQUARE_TERMINAL));
        assert!(Logo::Color(&BADGE).is_color());
        assert!(!Logo::Mono(&BADGE).is_color());
        assert!(!Logo::Glyph(&LAYERS).is_color());
    }

    #[test]
    fn each_kind_draws_square_at_the_size_given_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(
                |k| {
                    let tint = k.c.text_base;
                    rune::row()
                        .child(Logo::Glyph(&LAYERS).el(14.0, tint, false).key("glyph"))
                        .child(
                            Logo::Mono(&SQUARE_TERMINAL)
                                .el(16.0, tint, false)
                                .key("mono"),
                        )
                        .child(Logo::Color(&BADGE).el(20.0, tint, false).key("color"))
                        .child(Logo::Color(&BADGE).el(12.0, tint, true).key("gray"))
                },
                dark,
            );
            let side = |key: &str| {
                let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
                found.map(|e| (e.rect[2], e.rect[3]))
            };
            assert_eq!(side("glyph"), Some((14.0, 14.0)));
            assert_eq!(side("mono"), Some((16.0, 16.0)));
            assert_eq!(side("color"), Some((20.0, 20.0)));
            assert_eq!(side("gray"), Some((12.0, 12.0)));
        }
    }
}
