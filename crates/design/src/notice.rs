//! Atom. A notice: the `alert-circle` glyph at `sm` and a `caption` line in a status tone, on no
//! fill: the warning tone says why something needs the user, the danger tone why something cannot
//! go ahead. Its text carries the key, so the inspector reads the message under it.

use crate::icons::ALERT_CIRCLE;
use crate::tokens::{icon as glyph, space, text as style};
use rune::{Color, El, icon, row, text};
use rune_kit::Kit;

/// Says why something needs the user, keyed `key`.
pub fn warning_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    notice(key.into(), message.into(), k.c.warning.fg)
}

/// Says why something cannot go ahead, such as a blocked skill's validation, keyed `key`.
pub fn danger_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    notice(key.into(), message.into(), k.c.danger.fg)
}

fn notice(key: String, message: String, tone: Color) -> El {
    row()
        .gap(space::XS)
        .items_center()
        .min_w(0.0)
        .child(icon(&ALERT_CIRCLE, glyph::SM).color(tone).a11y_hidden())
        .child(text(message).key(key).font(style::CAPTION).color(tone))
}

#[cfg(test)]
mod tests {
    use super::{danger_notice, warning_notice};
    use crate::testing::drawn;
    use rune::El;
    use rune_kit::Kit;

    fn both(k: &Kit) -> El {
        rune::col()
            .child(warning_notice("why", "Different copy there", k))
            .child(danger_notice("blocked", "The skill folder is a link", k))
    }

    #[test]
    fn each_message_is_read_under_its_key_in_its_own_tone_in_both_modes() {
        for dark in [false, true] {
            let k = crate::kit::kit(dark);
            let elements = drawn(both, dark);
            let message = |key: &str| {
                let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
                let Some(found) = found else {
                    panic!("the message {key} is missing");
                };
                assert_eq!(found.role, "text");
                found.text.clone()
            };
            assert_eq!(message("why").as_deref(), Some("Different copy there"));
            assert_eq!(
                message("blocked").as_deref(),
                Some("The skill folder is a link")
            );
            let shown: Vec<_> = elements.iter().filter_map(|e| e.text.as_deref()).collect();
            assert_eq!(shown.len(), 2, "the glyphs say nothing");
            assert_ne!(k.c.warning.fg, k.c.text_base, "a tone of its own");
            assert_ne!(k.c.danger.fg, k.c.warning.fg, "each tone its own");
        }
    }
}
