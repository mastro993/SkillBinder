//! The design-system crate's token files, generated from `DESIGN.md`.
//!
//! `DESIGN.md` is the single source of truth. `cargo run -p xtask -- design-tokens` writes the
//! files from it, and `xtask verify` fails when either one differs: `tokens.rs`, the scales, and
//! `kit.rs`, the Rune `Kit` and its `Extra` colors (ADR 0045).
mod kit;
mod rust;
mod shadow;
mod spec;

use anyhow::{Context, ensure};
use spec::Spec;
use std::{fs, path::Path};

const SOURCE: &str = "DESIGN.md";
const TOKENS: &str = "crates/design/src/tokens.rs";
const KIT: &str = "crates/design/src/kit.rs";

/// Each generated file's path and contents.
fn render(design: &str) -> anyhow::Result<[(&'static str, String); 2]> {
    let spec = Spec::parse(design)?;
    Ok([(TOKENS, rust::render(&spec)?), (KIT, kit::render(&spec)?)])
}

fn source(root: &Path) -> anyhow::Result<String> {
    let path = root.join(SOURCE);
    fs::read_to_string(&path).with_context(|| format!("Could not read {}", path.display()))
}

/// Writes the token files from `DESIGN.md`.
pub fn write(root: &Path) -> anyhow::Result<()> {
    for (relative, contents) in render(&source(root)?)? {
        let path = root.join(relative);
        fs::write(&path, contents)
            .with_context(|| format!("Could not write {}", path.display()))?;
    }
    Ok(())
}

/// The token files must be what `DESIGN.md` generates.
pub fn verify(root: &Path) -> anyhow::Result<()> {
    for (relative, expected) in render(&source(root)?)? {
        let path = root.join(relative);
        let actual = fs::read_to_string(&path)
            .with_context(|| format!("Missing generated token file {}", path.display()))?;
        ensure!(
            actual == expected,
            "{relative} differs from {SOURCE}; edit {SOURCE}, not the generated file, and run `cargo run -p xtask -- design-tokens`"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::expect_used,
        reason = "Test assertions report fixture failures."
    )]
    use super::{SOURCE, render};
    use std::path::Path;

    fn design() -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        std::fs::read_to_string(root.join(SOURCE)).expect("DESIGN.md")
    }

    fn kit(design: &str) -> String {
        let [_, (_, kit)] = render(design).expect("tokens render");
        kit
    }

    #[test]
    fn the_kit_has_both_modes_with_their_own_values() {
        let kit = kit(&design());
        assert!(kit.contains("bg_accent: Color::srgb(0x0077B6),"));
        assert!(kit.contains("page: rgb(dark, 0xFFFFFF, 0x181A1D),"));
        assert!(kit.contains("text_base: rgb(dark, 0x1B1E23, 0xE9EBEE),"));
        assert!(kit.contains("bg_deep: rgb(dark, 0xE9EDF2, 0x0D0F12),"));
        // Radii and type come from the token scales, not from copies of their values.
        assert!(kit.contains("sm: radius::SM,"));
        assert!(kit.contains("ui: text::BODY_SM,"));
    }

    #[test]
    fn roles_without_a_palette_field_become_extra() {
        let kit = kit(&design());
        assert!(kit.contains("pub sidebar_foreground: Color,"));
        assert!(kit.contains("sidebar_foreground: rgb(dark, 0x3C4045, 0xB6BBC1),"));
        // The hairline is the palette's muted border.
        assert!(kit.contains("border_muted: rgb(dark, 0xEBEFF4, 0x212427),"));
        assert!(!kit.contains("pub hairline: Color,"));
        assert!(kit.contains("(\"pink\", self.preset_pink),"));
        assert!(!kit.contains("pub primary: Color,"));
    }

    #[test]
    fn shadows_double_the_blur_for_rune() {
        // `overlay` is "0 1px … , 0 10px 15px -3px …, 0 4px 6px -4px …" in DESIGN.md.
        let kit = kit(&design());
        assert!(kit.contains("layer(0.0, 10.0, 30.0, -3.0, Color::BLACK.alpha(0.1)),"));
        assert!(
            kit.contains("layer(0.0, 0.0, 0.0, 1.0, rgb(dark, 0x1B1E23, 0xE9EBEE).alpha(0.1)),")
        );
    }

    #[test]
    fn the_tokens_keep_type_levels_as_rune_text_styles() {
        let [(_, tokens), _] = render(&design()).expect("tokens render");
        assert!(
            tokens
                .contains("pub const LABEL_MD: TextStyle = TextStyle::new(13.0, 520.0).lh(18.2);")
        );
        assert!(tokens.contains(".mono();"));
        assert!(tokens.contains("pub const XXS: f32 = 2.0;"));
        assert!(!tokens.contains("Tone"));
    }

    #[test]
    fn a_dark_color_without_a_light_sibling_is_refused() {
        let broken = design().replacen("colors:\n", "colors:\n  orphan-dark: \"#000000\"\n", 1);
        let error = render(&broken).expect_err("refused").to_string();
        assert!(error.contains("orphan-dark"), "{error}");
    }

    #[test]
    fn a_color_with_no_destination_is_refused() {
        let broken = design().replacen("colors:\n", "colors:\n  mystery: \"#000000\"\n", 1);
        let error = format!("{:#}", render(&broken).expect_err("refused"));
        assert!(
            error.contains("colors.mystery has no destination"),
            "{error}"
        );
    }

    #[test]
    fn a_role_the_kit_needs_is_required() {
        let broken = design().replacen("  ring: \"#0077B6\"\n", "", 1);
        let error = format!("{:#}", render(&broken).expect_err("refused"));
        assert!(error.contains("colors.ring"), "{error}");
    }
}
