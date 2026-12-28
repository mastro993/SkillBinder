//! Atom. A notice: the `alert-circle` glyph at `sm` and a line in a status tone, on no fill. The
//! warning tone says why something needs the user, the danger tone why something cannot go ahead,
//! the info tone what changed, and the success tone, with the `check-circle` glyph, what is done.
//! In a row or a popover it is a `caption` line, which wraps where the row is narrow; [`page_notice`] is a page's or a dialog's, in
//! `body-sm`, and wraps beside its glyph. [`quiet_notice`] and [`working_notice`] are its muted
//! forms: a fact that is no status, and work in flight behind Kit's spinner. [`glyph_notice`] is
//! muted behind a glyph of its own. Its text carries the key, so the inspector reads the message
//! under it.

use crate::icons::{ALERT_CIRCLE, CHECK_CIRCLE};
use crate::status_glyph::Status;
use crate::tokens::{icon as glyph, space, text as style};
use rune::{Color, El, Icon, TextStyle, icon, row, text};
use rune_kit::{Kit, Spinner};

/// Says why something needs the user, keyed `key`.
pub fn warning_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    caption(Status::Warning, key.into(), message.into(), k)
}

/// Says why something cannot go ahead, such as a blocked skill's validation, keyed `key`.
pub fn danger_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    caption(Status::Danger, key.into(), message.into(), k)
}

/// Says `message` across a page or a dialog, in `status`'s tone, keyed `key`.
pub fn page_notice(
    key: impl Into<String>,
    status: Status,
    message: impl Into<String>,
    k: &Kit,
) -> El {
    let art = match status {
        Status::Success => &CHECK_CIRCLE,
        Status::Info | Status::Warning | Status::Danger => &ALERT_CIRCLE,
    };
    let tone = status.tone(k);
    page(key.into(), message.into(), mark(art, tone), tone)
}

/// Says `message` across a page in the muted tone, keyed `key`.
pub fn quiet_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    let tone = k.c.text_muted;
    page(key.into(), message.into(), mark(&ALERT_CIRCLE, tone), tone)
}

/// Says `message` in `font` and the muted tone behind the glyph `art`, keyed `key`, such as
/// Explore's offline line behind a cloud.
pub fn glyph_notice(
    key: impl Into<String>,
    art: &'static Icon,
    font: TextStyle,
    message: impl Into<String>,
    k: &Kit,
) -> El {
    let tone = k.c.text_muted;
    let words = text(message.into())
        .key(key.into())
        .wrap()
        .min_w(0.0)
        .shrink();
    notice(mark(art, tone), font, words, tone)
}

/// Says what a page waits on, `message`, in the muted tone behind Kit's spinner, keyed `key`.
pub fn working_notice(key: impl Into<String>, message: impl Into<String>, k: &Kit) -> El {
    let spinner = Spinner::new().build(k).a11y_hidden();
    page(key.into(), message.into(), spinner, k.c.text_muted)
}

fn mark(art: &'static Icon, tone: Color) -> El {
    icon(art, glyph::SM).color(tone).a11y_hidden()
}

fn caption(status: Status, key: String, message: String, k: &Kit) -> El {
    let tone = status.tone(k);
    let words = text(message).key(key).wrap().min_w(0.0).shrink();
    notice(mark(&ALERT_CIRCLE, tone), style::CAPTION, words, tone)
}

fn page(key: String, message: String, mark: El, tone: Color) -> El {
    let frame = format!("{key}-notice");
    let words = text(message).key(key).wrap().min_w(0.0).shrink();
    notice(mark, style::BODY_SM, words, tone).key(frame)
}

fn notice(mark: El, font: TextStyle, words: El, tone: Color) -> El {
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
    use super::{
        danger_notice, glyph_notice, page_notice, quiet_notice, warning_notice, working_notice,
    };
    use crate::icons::CLOUD;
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
        let each = TONES.map(|status| page_notice(format!("{status:?}"), status, LONG, k));
        rune::col()
            .w_full()
            .children(each)
            .child(quiet_notice("Quiet", LONG, k))
            .child(working_notice("Working", LONG, k))
    }

    fn narrow(k: &Kit) -> El {
        rune::col()
            .w_full()
            .child(glyph_notice("Glyph", &CLOUD, style::CAPTION, LONG, k))
            .child(danger_notice("Row", LONG, k))
    }

    const TONES: [Status; 4] = [
        Status::Info,
        Status::Warning,
        Status::Danger,
        Status::Success,
    ];

    #[test]
    fn a_long_notice_wraps_beside_its_glyph_in_each_tone() {
        for dark in [false, true] {
            let k = crate::kit::kit(dark);
            let mut elements = drawn(page, dark);
            elements.extend(drawn(narrow, dark));
            let tones = [
                ("Info", k.c.info.fg),
                ("Warning", k.c.warning.fg),
                ("Danger", k.c.danger.fg),
                ("Success", k.c.success.fg),
                ("Quiet", k.c.text_muted),
                ("Working", k.c.text_muted),
                ("Glyph", k.c.text_muted),
                ("Row", k.c.danger.fg),
            ];
            for (key, tone) in tones {
                let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
                let Some(line) = found else {
                    panic!("the notice {key} is missing");
                };
                assert_eq!(line.text.as_deref(), Some(LONG));
                let line_height = style::BODY_SM.line_height;
                assert!(line.rect[3] > line_height, "{key} wraps");
                assert!(line.rect[0] > 0.0, "beside its glyph");
                assert_eq!(line.text_color, Some(tone), "{key}");
            }
        }
    }
}
