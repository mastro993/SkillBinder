//! Atom. A notice: the `alert-circle` glyph at `sm` and a line in a status tone, on no fill. The
//! warning tone says why something needs the user, the danger tone why something cannot go ahead,
//! and the info tone what changed. In a row or a popover it is a `caption` line; [`page_notice`]
//! is a page's or a dialog's, in `body-sm`, and wraps beside its glyph. Its text carries the key,
//! so the inspector reads the message under it.

use crate::icons::ALERT_CIRCLE;
use crate::status_glyph::Status;
use crate::tokens::{icon as glyph, space, text as style};
use rune::{El, TextStyle, icon, row, text};
use rune_kit::Kit;

/// Says why something needs the user, keyed `key`.
pub fn warning_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    notice(
        Status::Warning,
        style::CAPTION,
        text(message.into()).key(key.into()),
        k,
    )
}

/// Says why something cannot go ahead, such as a blocked skill's validation, keyed `key`.
pub fn danger_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    notice(
        Status::Danger,
        style::CAPTION,
        text(message.into()).key(key.into()),
        k,
    )
}

/// Says `message` across a page or a dialog, in `status`'s tone, keyed `key`.
pub fn page_notice(
    key: impl Into<String>,
    status: Status,
    message: impl Into<String>,
    k: &Kit,
) -> El {
    let key = key.into();
    let frame = format!("{key}-notice");
    let words = text(message.into()).key(key);
    notice(status, style::BODY_SM, words.wrap().min_w(0.0).shrink(), k).key(frame)
}

fn notice(status: Status, font: TextStyle, words: El, k: &Kit) -> El {
    let tone = status.tone(k);
    let mark = icon(&ALERT_CIRCLE, glyph::SM).color(tone).a11y_hidden();
    let mark = row().h(font.line_height).items_center().child(mark);
    row()
        .gap(space::XS)
        .items_start()
        .min_w(0.0)
        .child(mark)
        .child(words.font(font).color(tone))
}

#[cfg(test)]
mod tests {
    use super::{danger_notice, page_notice, warning_notice};
    use crate::status_glyph::Status;
    use crate::testing::drawn;
    use crate::tokens::text as style;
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
    const LONG: &str = "Changed outside SkillBinder. Reinstall restores the content its record \
        holds.";

    fn page(k: &Kit) -> El {
        let each = [Status::Info, Status::Warning, Status::Danger];
        let each = each.map(|status| page_notice(format!("{status:?}"), status, LONG, k));
        rune::col().w_full().children(each)
    }

    #[test]
    fn a_pages_notice_wraps_beside_its_glyph_in_each_tone() {
        for dark in [false, true] {
            let elements = drawn(page, dark);
            for key in ["Info", "Warning", "Danger"] {
                let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
                let Some(line) = found else {
                    panic!("the notice {key} is missing");
                };
                assert_eq!(line.text.as_deref(), Some(LONG));
                assert!(line.rect[3] >= 2.0 * style::BODY_SM.line_height, "wraps");
                assert!(line.rect[0] > 0.0, "beside its glyph");
            }
        }
    }
}
