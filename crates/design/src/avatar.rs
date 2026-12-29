//! Atom. A person's or an organization's avatar, such as a catalog creator's: their image clipped
//! to a circle, or, without one, the initials of their name on the muted fill. The name sits
//! beside it, so assistive technology does not read it.

use crate::tokens::radius;
use rune::{El, Pixels, SurfaceFit, TextStyle, el, text};
use rune_kit::Kit;

/// The initials' size as a share of the circle's.
const INITIALS_SHARE: f32 = 0.42;
const INITIALS_WEIGHT: f32 = 600.0;

/// `name`'s avatar, `size` points across, showing `image` once there is one.
pub fn avatar(name: &str, image: Option<&Pixels>, size: f32, k: &Kit) -> El {
    let circle = el()
        .size(size, size)
        .radius(radius::FULL)
        .clip_rounded(radius::FULL)
        .a11y_hidden();
    match image {
        Some(image) => circle.pixels_fit(image, SurfaceFit::Fill),
        None => {
            let font = TextStyle::new(size * INITIALS_SHARE, INITIALS_WEIGHT).lh(size);
            let initials = text(initials(name)).font(font).color(k.c.text_muted);
            circle.fill(k.c.hover).center().child(initials)
        }
    }
}

/// The first letter of `name`'s first two words, in capitals.
fn initials(name: &str) -> String {
    let words = name.split_whitespace().take(2);
    let first = words.filter_map(|word| word.chars().find(|letter| letter.is_alphanumeric()));
    first.flat_map(char::to_uppercase).collect()
}

#[cfg(test)]
mod tests {
    use super::{avatar, initials};
    use crate::kit::kit;
    use crate::testing::drawn;
    use crate::tokens::space;
    use rune::{El, Pixels, row};
    use rune_kit::Kit;

    fn both(k: &Kit) -> El {
        let image = Pixels::from_rgba(1, 1, vec![0, 119, 182, 255]);
        let shown = |image| avatar("Northwind Labs", image, space::CONTROL_MD, k);
        row()
            .child(shown(None).key("initials"))
            .child(shown(Some(&image)).key("image"))
    }

    #[test]
    fn an_avatar_is_its_image_or_the_names_initials_in_one_size_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(both, dark);
            let find = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key));
            for key in ["initials", "image"] {
                let side = find(key).map(|e| (e.rect[2], e.rect[3]));
                assert_eq!(side, Some((space::CONTROL_MD, space::CONTROL_MD)), "{key}");
            }
            let fill = find("initials").and_then(|e| e.effective_fill);
            assert_eq!(fill, Some(kit(dark).c.hover));
            let texts: Vec<_> = elements.iter().filter_map(|e| e.text.as_deref()).collect();
            assert_eq!(texts, ["NL"], "an image shows no initials");
        }
    }

    #[test]
    fn initials_take_two_words_at_most_and_skip_signs() {
        for (name, letters) in [
            ("Lumen Studio Berlin", "LS"),
            ("quill", "Q"),
            ("Quill & Co", "Q"),
            ("@ada (lovelace)", "AL"),
            ("élan", "É"),
            ("", ""),
        ] {
            assert_eq!(initials(name), letters, "{name}");
        }
    }
}
