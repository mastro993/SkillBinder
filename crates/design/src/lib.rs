//! The design system: the tokens `DESIGN.md` specifies, the app's Rune [`Kit`](rune_kit::Kit)
//! built from them, and feature metrics on the token scales. See the crate README.

pub mod avatar_stack;
pub mod breadcrumb;
pub mod card_list;
pub mod chip;
pub mod code_block;
pub mod dialog;
pub mod diff_view;
pub mod empty_state;
pub mod explore;
pub mod flash;
mod frontmatter;
pub mod glyphs;
pub mod icons;
pub mod kit;
pub mod library;
pub mod logo;
pub mod markdown;
pub mod notice;
pub mod onboarding;
pub mod page;
pub mod progress;
pub mod section_header;
pub mod select_tile;
pub mod sidebar;
pub mod skill_card;
pub mod split_button;
pub mod status_glyph;
#[cfg(feature = "native-test")]
pub mod stories;
pub mod sync;
#[cfg(test)]
mod testing;
pub mod toggle_chip;
pub mod tokens;

/// The sans and monospace families the app passes to Rune's `AppSpec::families`: the system
/// fonts, SF Pro and SF Mono on macOS (`DESIGN.md` § Typography).
pub const FONT_FAMILIES: (&str, &str) = ("system-ui", "ui-monospace");

/// Height of the window header row.
pub const HEADER_HEIGHT: f32 = tokens::space::HEADER;
/// Label size of the Library header's folder tabs.
pub const FOLDER_TAB_SIZE: f32 = tokens::text::BODY_SM.size;

/// Top-left of the 14 pt macOS traffic lights, vertically centred in the header row.
pub const TRAFFIC_LIGHTS_ORIGIN: (f32, f32) = (tokens::space::XL, (HEADER_HEIGHT - 14.0) / 2.0);

#[cfg(test)]
mod tests {
    use super::kit::{Extra, kit};
    use rune::Color;

    #[test]
    fn both_modes_carry_their_own_colors() {
        let (light, dark) = (kit(false), kit(true));
        assert!(!light.dark && dark.dark);
        assert_eq!(light.c.bg_accent, Color::srgb(0x0077B6));
        assert_eq!(light.c.bg_deep, Color::srgb(0xE9EDF2));
        assert_eq!(dark.c.bg_deep, Color::srgb(0x0D0F12));
        assert_eq!(light.radius.sm, 6.0);
        assert_eq!(dark.radius.lg, 10.0);
    }

    #[test]
    fn the_primary_button_and_a_ticked_checkbox_are_white_on_the_accent_in_both_modes() {
        use rune_kit::{ButtonSkin, ButtonVariant};
        let (accent, white) = (Color::srgb(0x0077B6), Color::srgb(0xFFFFFF));
        for dark in [false, true] {
            let k = kit(dark);
            let skin = ButtonSkin::for_variant(&k, ButtonVariant::Submit);
            assert_eq!((skin.fill, skin.ink), (accent, white), "dark: {dark}");
            let checkbox = k.metrics.checkbox.map(|c| (c.fill, c.mark));
            assert_eq!(checkbox, Some((accent, white)), "dark: {dark}");
        }
    }

    #[test]
    fn extra_is_read_from_the_kit_in_its_mode() {
        assert_eq!(
            kit(false).ext::<Extra>().sidebar_foreground,
            Color::srgb(0x3C4045)
        );
        assert_eq!(
            kit(true).ext::<Extra>().sidebar_foreground,
            Color::srgb(0xB6BBC1)
        );
        assert_eq!(kit(true).ext::<Extra>().presets().len(), 8);
    }

    #[test]
    fn type_levels_are_rune_text_styles() {
        let label = crate::tokens::text::LABEL_MD;
        assert_eq!((label.size, label.weight), (13.0, 520.0));
        assert_eq!(kit(false).ty.ui_medium, label);
    }
}
