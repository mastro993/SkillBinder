//! The icon's artwork in `assets/tray`: SkillBinder's mark as a one-color glyph, with a dot
//! variant for when something waits for the user (spec rule 14, D6).

use rune::{TrayError, TrayIcon};

macro_rules! artwork {
    ($file:literal) => {
        include_bytes!(concat!("../../../../assets/tray/", $file, ".png"))
    };
}

/// The template Rune tints: for the menu bar on macOS, by the taskbar's theme on Windows.
const TEMPLATE: &[u8] = artwork!("tray-template");
const TEMPLATE_DOT: &[u8] = artwork!("tray-template-dot");
/// A black glyph for light panels, smallest first.
const BLACK: [&[u8]; 4] = [
    artwork!("tray-black-16"),
    artwork!("tray-black-20"),
    artwork!("tray-black-24"),
    artwork!("tray-black-32"),
];
const BLACK_DOT: [&[u8]; 4] = [
    artwork!("tray-black-dot-16"),
    artwork!("tray-black-dot-20"),
    artwork!("tray-black-dot-24"),
    artwork!("tray-black-dot-32"),
];
/// A white glyph for dark panels, smallest first.
const WHITE: [&[u8]; 4] = [
    artwork!("tray-white-16"),
    artwork!("tray-white-20"),
    artwork!("tray-white-24"),
    artwork!("tray-white-32"),
];
const WHITE_DOT: [&[u8]; 4] = [
    artwork!("tray-white-dot-16"),
    artwork!("tray-white-dot-20"),
    artwork!("tray-white-dot-24"),
    artwork!("tray-white-dot-32"),
];

/// The icon this platform shows, with the dot or without: the template on macOS and Windows,
/// and on Linux, whose hosts don't tint it, every size of the glyph that contrasts with a `dark`
/// desktop or a light one, for the host to pick from.
pub(super) fn icon(dark: bool, dot: bool) -> Result<TrayIcon, TrayError> {
    if !cfg!(target_os = "linux") {
        let template = if dot { TEMPLATE_DOT } else { TEMPLATE };
        return Ok(TrayIcon::from_png(template)?.template(true));
    }
    let [smallest, larger @ ..] = match (dark, dot) {
        (true, false) => WHITE,
        (true, true) => WHITE_DOT,
        (false, false) => BLACK,
        (false, true) => BLACK_DOT,
    };
    larger
        .iter()
        .try_fold(TrayIcon::from_png(smallest)?, |icon, file| {
            Ok(icon.with_representation(TrayIcon::from_png(file)?))
        })
}

#[cfg(test)]
mod tests {
    use super::{BLACK, BLACK_DOT, TEMPLATE, TEMPLATE_DOT, WHITE, WHITE_DOT, icon};
    use rune::{TrayError, TrayIcon};

    #[test]
    fn every_file_is_a_square_image_of_its_size() -> Result<(), TrayError> {
        let sized = [BLACK, WHITE, BLACK_DOT, WHITE_DOT]
            .iter()
            .flatten()
            .zip([16, 20, 24, 32].repeat(4))
            .chain([(&TEMPLATE, 44), (&TEMPLATE_DOT, 44)]);
        for (file, size) in sized {
            // Fitting it to its own size leaves it as it is.
            let image = TrayIcon::from_png(file)?;
            assert_eq!(TrayIcon::from_png_resized(file, size)?, image);
            assert_ne!(TrayIcon::from_png_resized(file, size + 1)?, image);
        }
        Ok(())
    }

    #[test]
    fn the_dot_variant_differs_from_the_plain_one() -> Result<(), TrayError> {
        for dark in [false, true] {
            assert_ne!(icon(dark, false)?, icon(dark, true)?);
        }
        Ok(())
    }

    #[test]
    fn linux_follows_the_desktop_and_the_others_show_the_template() -> Result<(), TrayError> {
        for dot in [false, true] {
            let (light, dark) = (icon(false, dot)?, icon(true, dot)?);
            if cfg!(target_os = "linux") {
                assert_ne!(light, dark);
            } else {
                let template = if dot { TEMPLATE_DOT } else { TEMPLATE };
                assert_eq!(light, TrayIcon::from_png(template)?.template(true));
                assert_eq!(light, dark);
            }
        }
        Ok(())
    }
}
