//! Atom. A warning notice: the `alert-circle` glyph at `sm` and a `caption` line in the warning
//! tone, on no fill. Its text carries the key, so the inspector reads the message under it.

use crate::icons::ALERT_CIRCLE;
use crate::tokens::{icon as glyph, space, text as style};
use rune::{El, icon, row, text};
use rune_kit::Kit;

/// Says why something needs the user, keyed `key`.
pub fn warning_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    let tone = k.c.warning.fg;
    row()
        .gap(space::XS)
        .items_center()
        .min_w(0.0)
        .child(icon(&ALERT_CIRCLE, glyph::SM).color(tone).a11y_hidden())
        .child(
            text(message.into())
                .key(key.into())
                .font(style::CAPTION)
                .color(tone),
        )
}

#[cfg(test)]
mod tests {
    use super::warning_notice;
    use crate::testing::drawn;

    #[test]
    fn the_message_is_read_under_its_key_in_the_warning_tone_in_both_modes() {
        for dark in [false, true] {
            let k = crate::kit::kit(dark);
            let elements = drawn(|k| warning_notice("why", "Different copy there", k), dark);
            let why = elements.iter().find(|e| e.key.as_deref() == Some("why"));
            let Some(why) = why else {
                panic!("the message is missing");
            };
            assert_eq!(why.text.as_deref(), Some("Different copy there"));
            assert_eq!(why.role, "text");
            let shown: Vec<_> = elements.iter().filter_map(|e| e.text.as_deref()).collect();
            assert_eq!(shown, ["Different copy there"], "the glyph says nothing");
            assert_ne!(k.c.warning.fg, k.c.text_base, "a tone of its own");
        }
    }
}
