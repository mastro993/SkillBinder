//! Atom. A status glyph: an icon at `sm` in a status `-text` tone, with a tooltip saying what it
//! marks. Its accessible name is the tooltip's first line.

use crate::tokens::icon as size;
use rune::{Color, El, Icon, icon};
use rune_kit::Kit;

/// What a status glyph marks or a notice says, which sets its tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Something new, such as an update: `info-text`.
    Info,
    /// Something to look at: `warning-text`.
    Warning,
    /// Something broken: `danger-text`.
    Danger,
    /// Something done: `success-text`.
    Success,
}

impl Status {
    /// Its `-text` tone.
    pub(crate) fn tone(self, k: &Kit) -> Color {
        match self {
            Self::Info => k.c.info.fg,
            Self::Warning => k.c.warning.fg,
            Self::Danger => k.c.danger.fg,
            Self::Success => k.c.success.fg,
        }
    }
}

/// `art` marking `status`, keyed `key` and explained by `tooltip`: an image named by the
/// tooltip's first line.
pub fn status_glyph(
    key: impl Into<String>,
    status: Status,
    art: &'static Icon,
    tooltip: impl Into<String>,
    k: &Kit,
) -> El {
    let tooltip = tooltip.into();
    let name = tooltip.lines().next().unwrap_or_default().to_owned();
    icon(art, size::SM)
        .color(status.tone(k))
        .role("image")
        .label(name)
        .help(tooltip)
        .key(key.into())
}

#[cfg(test)]
mod tests {
    use super::{Status, status_glyph};
    use crate::icons::ALERT_CIRCLE;
    use crate::testing::drawn;
    use crate::tokens::icon;
    use rune::El;
    use rune_kit::Kit;

    const ALL: [Status; 4] = [
        Status::Info,
        Status::Warning,
        Status::Danger,
        Status::Success,
    ];
    const TIP: &str = "Changed outside SkillBinder\nReinstall restores it";

    fn glyphs(k: &Kit) -> El {
        let each = ALL.map(|s| status_glyph(format!("{s:?}"), s, &ALERT_CIRCLE, TIP, k));
        rune::row().children(each)
    }

    #[test]
    fn each_status_is_an_image_named_by_the_first_tooltip_line_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(glyphs, dark);
            for status in ALL {
                let key = format!("{status:?}");
                let found = elements.iter().find(|e| e.key.as_deref() == Some(&key));
                let Some(glyph) = found else {
                    panic!("{key} is missing");
                };
                assert_eq!(glyph.role, "image");
                let name = glyph.accessible_name.as_deref();
                assert_eq!(name, Some("Changed outside SkillBinder"));
                assert_eq!(glyph.help.as_deref(), Some(TIP));
                assert_eq!((glyph.rect[2], glyph.rect[3]), (icon::SM, icon::SM));
            }
        }
    }

    #[test]
    fn each_status_has_a_tone_of_its_own() {
        for dark in [false, true] {
            let k = crate::kit::kit(dark);
            let tones = ALL.map(|status| status.tone(&k));
            assert!(tones[0] != tones[1] && tones[1] != tones[2] && tones[0] != tones[2]);
        }
    }
}
