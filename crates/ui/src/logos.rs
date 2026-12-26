//! What an agent or a skill directory draws: the agent's official logo, which
//! `assets/agent-logos/inventory.json` records, in full color where its source has a color
//! variant; the square terminal glyph for an agent without one; the layers glyph for Universal.
//! The design crate draws a [`Logo`] but knows neither the artwork nor the readers.

use crate::pages::library::copies::Reader;
use rune::{El, Icon};
use rune_kit::Kit;
use skillbinder_design::icons::{LAYERS, SQUARE_TERMINAL};
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::{icon as glyph, opacity};

macro_rules! logos {
    ($table:ident, $suffix:literal, [$($id:literal),* $(,)?]) => {
        static $table: &[(&str, Icon)] = &[$((
            $id,
            Icon::svg(
                concat!("agent-", $id, $suffix),
                include_str!(concat!("../../../assets/agent-logos/", $id, $suffix, ".svg")),
            ),
        )),*];
    };
}

logos!(
    MONO,
    "",
    [
        "amp",
        "antigravity-cli",
        "antigravity",
        "claude-code",
        "cline",
        "codebuddy",
        "codex",
        "command-code",
        "cursor",
        "devin",
        "fx",
        "gemini-cli",
        "github-copilot",
        "goose",
        "grok",
        "hermes-agent",
        "junie",
        "kilo",
        "kimi-code-cli",
        "kiro-cli",
        "minimax-code",
        "mistral-vibe",
        "openclaw",
        "opencode",
        "openhands",
        "pi",
        "qoder-cn",
        "qoder",
        "qwen-code",
        "replit",
        "roo",
        "trae-cn",
        "trae",
        "warp",
        "windsurf",
        "zed",
        "zencoder",
    ]
);

logos!(
    COLOR,
    "-color",
    [
        "amp",
        "antigravity-cli",
        "antigravity",
        "claude-code",
        "codebuddy",
        "codex",
        "devin",
        "gemini-cli",
        "junie",
        "kimi-code-cli",
        "kiro-cli",
        "minimax-code",
        "mistral-vibe",
        "openclaw",
        "openhands",
        "qoder-cn",
        "qoder",
        "qwen-code",
        "replit",
        "trae-cn",
        "trae",
        "zencoder",
    ]
);

fn find(table: &'static [(&str, Icon)], id: &str) -> Option<&'static Icon> {
    table
        .iter()
        .find_map(|(known, icon)| (*known == id).then_some(icon))
}

/// Registry agent `id`'s full-color logo, else its monochrome logo, else the square terminal
/// glyph.
pub(crate) fn agent_logo(id: &str) -> Logo {
    find(COLOR, id)
        .map(Logo::Color)
        .or_else(|| find(MONO, id).map(Logo::Mono))
        .unwrap_or(Logo::Glyph(&SQUARE_TERMINAL))
}

/// The layers glyph for Universal, otherwise the reading agent's logo.
pub(crate) fn reader_logo(reader: &Reader) -> Logo {
    match reader {
        Reader::Universal(_) => Logo::Glyph(&LAYERS),
        Reader::Agent(id) => agent_logo(id),
    }
}

/// What a pill that turns a directory on and off draws for its `reader`: the logo in its own
/// colors while `on`, muted and gray while off.
pub(crate) fn toggled_logo(reader: &Reader, on: bool, k: &Kit) -> El {
    let logo = reader_logo(reader);
    let ink = if on { k.c.text_base } else { k.c.text_muted };
    let mark = logo.el(glyph::MD, ink, !on);
    match !on && logo.is_color() {
        true => mark.opacity(opacity::INACTIVE),
        false => mark,
    }
}

/// The layers glyph for Universal, otherwise the reading agent's monochrome logo, else the
/// square terminal glyph: the sidebar's rows tint it like their other glyphs.
pub(crate) fn mono_reader_logo(reader: &Reader) -> Logo {
    match reader {
        Reader::Universal(_) => Logo::Glyph(&LAYERS),
        Reader::Agent(id) => find(MONO, id)
            .map(Logo::Mono)
            .unwrap_or(Logo::Glyph(&SQUARE_TERMINAL)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_draws_its_color_logo_then_its_mono_one_then_the_terminal_glyph() {
        assert!(matches!(agent_logo("claude-code"), Logo::Color(_)));
        assert!(matches!(agent_logo("cursor"), Logo::Mono(_)));
        assert_eq!(agent_logo("unknown"), Logo::Glyph(&SQUARE_TERMINAL));
        let universal = Reader::Universal(Vec::new());
        assert_eq!(reader_logo(&universal), Logo::Glyph(&LAYERS));
    }

    #[test]
    fn the_sidebar_draws_only_monochrome_logos() {
        let agent = |id: &str| mono_reader_logo(&Reader::Agent(id.to_owned()));
        assert!(matches!(agent("claude-code"), Logo::Mono(_)));
        assert!(matches!(agent("cursor"), Logo::Mono(_)));
        assert_eq!(agent("unknown"), Logo::Glyph(&SQUARE_TERMINAL));
        let universal = Reader::Universal(Vec::new());
        assert_eq!(mono_reader_logo(&universal), Logo::Glyph(&LAYERS));
    }

    /// The tables hold exactly the inventoried logos, so a new logo is drawn and none is drawn
    /// without its recorded source.
    #[test]
    fn the_tables_hold_every_inventoried_logo() {
        let inventory = include_str!("../../../assets/agent-logos/inventory.json");
        let files = MONO
            .iter()
            .map(|(id, _)| format!("\"file\": \"{id}.svg\""))
            .chain(
                COLOR
                    .iter()
                    .map(|(id, _)| format!("\"file\": \"{id}-color.svg\"")),
            );
        for file in files {
            assert!(inventory.contains(&file), "{file} is inventoried");
        }
        let inventoried = inventory.matches("\"file\":").count();
        assert_eq!(MONO.len() + COLOR.len(), inventoried);
        assert!(COLOR.iter().all(|(id, _)| find(MONO, id).is_some()));
    }
}
