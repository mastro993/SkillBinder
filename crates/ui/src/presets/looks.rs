//! The one home of how presets and workspaces look: each preset glyph's artwork and name, and
//! each color's name. The sidebar, its Color and Icon menus, and anything else that draws a
//! preset or workspace glyph read them here.

use rune::Icon;
use skillbinder_design::icons::{
    API, BOOK, BOOKMARK, BRAIN, BRIEFCASE, BRUSH, BUG, CALENDAR, CHART, CHAT, CHIP, CLOUD,
    CODE_FOLDER, COMMAND_LINE, DATABASE, FIRE, FLAG, GLOBE, HEART, IDEA, IMAGE, LAYERS, MAGIC_WAND,
    MUSIC, NOTE, PACKAGE, PEOPLE, PUZZLE, QUILL, ROBOT, ROCKET, SERVER, SHIELD, SOURCE_CODE,
    SPARKLES, STAR, TAG, TARGET, TRANSLATE, VIDEO, WRENCH,
};
use skillbinder_proto::{PresetColor, PresetIcon};

/// Every preset glyph in declaration order, so a glyph's discriminant is its row, with its
/// artwork and the name the Icon menu reads.
static GLYPHS: [(PresetIcon, &Icon, &str); PresetIcon::ALL.len()] = [
    (PresetIcon::Layers, &LAYERS, "Layers"),
    (PresetIcon::Star, &STAR, "Star"),
    (PresetIcon::Heart, &HEART, "Heart"),
    (PresetIcon::Bookmark, &BOOKMARK, "Bookmark"),
    (PresetIcon::Flag, &FLAG, "Flag"),
    (PresetIcon::Tag, &TAG, "Tag"),
    (PresetIcon::Target, &TARGET, "Target"),
    (PresetIcon::Fire, &FIRE, "Fire"),
    (PresetIcon::Rocket, &ROCKET, "Rocket"),
    (PresetIcon::Globe, &GLOBE, "Globe"),
    (PresetIcon::Code, &SOURCE_CODE, "Code"),
    (PresetIcon::Terminal, &COMMAND_LINE, "Terminal"),
    (PresetIcon::Bug, &BUG, "Bug"),
    (PresetIcon::Database, &DATABASE, "Database"),
    (PresetIcon::Server, &SERVER, "Server"),
    (PresetIcon::Cloud, &CLOUD, "Cloud"),
    (PresetIcon::Api, &API, "API"),
    (PresetIcon::Chip, &CHIP, "Chip"),
    (PresetIcon::Package, &PACKAGE, "Package"),
    (PresetIcon::Puzzle, &PUZZLE, "Puzzle"),
    (PresetIcon::Wrench, &WRENCH, "Wrench"),
    (PresetIcon::Shield, &SHIELD, "Shield"),
    (PresetIcon::Sparkles, &SPARKLES, "Sparkles"),
    (PresetIcon::Brain, &BRAIN, "Brain"),
    (PresetIcon::Robot, &ROBOT, "Robot"),
    (PresetIcon::MagicWand, &MAGIC_WAND, "Magic Wand"),
    (PresetIcon::Idea, &IDEA, "Idea"),
    (PresetIcon::Book, &BOOK, "Book"),
    (PresetIcon::Note, &NOTE, "Note"),
    (PresetIcon::Quill, &QUILL, "Quill"),
    (PresetIcon::Translate, &TRANSLATE, "Translate"),
    (PresetIcon::Brush, &BRUSH, "Brush"),
    (PresetIcon::Image, &IMAGE, "Image"),
    (PresetIcon::Video, &VIDEO, "Video"),
    (PresetIcon::Music, &MUSIC, "Music"),
    (PresetIcon::Chart, &CHART, "Chart"),
    (PresetIcon::Calendar, &CALENDAR, "Calendar"),
    (PresetIcon::Chat, &CHAT, "Chat"),
    (PresetIcon::People, &PEOPLE, "People"),
    (PresetIcon::Briefcase, &BRIEFCASE, "Briefcase"),
];

/// The artwork of preset glyph `icon`.
pub(crate) fn glyph(icon: PresetIcon) -> &'static Icon {
    GLYPHS[icon as usize].1
}

/// The name of preset glyph `icon`, as the Icon menu reads it.
pub(crate) fn glyph_name(icon: PresetIcon) -> &'static str {
    GLYPHS[icon as usize].2
}

/// The name of `color`, or None for no color, as the Color menu reads it.
pub(crate) fn color_name(color: Option<PresetColor>) -> &'static str {
    match color {
        None => "None",
        Some(PresetColor::Gray) => "Gray",
        Some(PresetColor::Red) => "Red",
        Some(PresetColor::Orange) => "Orange",
        Some(PresetColor::Yellow) => "Yellow",
        Some(PresetColor::Green) => "Green",
        Some(PresetColor::Blue) => "Blue",
        Some(PresetColor::Purple) => "Purple",
        Some(PresetColor::Pink) => "Pink",
        Some(PresetColor::Custom(_)) => "Custom",
    }
}

/// The artwork of a workspace's glyph: its preset glyph, or the folder for none.
pub(crate) fn workspace_glyph(icon: Option<PresetIcon>) -> &'static Icon {
    icon.map_or(&CODE_FOLDER, glyph)
}

#[cfg(test)]
mod tests {
    use super::GLYPHS;
    use skillbinder_proto::PresetIcon;
    use std::collections::BTreeSet;

    #[test]
    fn every_glyph_has_its_row_and_a_name_of_its_own() {
        for (at, (icon, _, _)) in GLYPHS.iter().enumerate() {
            assert_eq!(*icon as usize, at, "{icon:?} sits at its discriminant");
            assert_eq!(PresetIcon::ALL[at], *icon);
        }
        let names: BTreeSet<&str> = GLYPHS.iter().map(|(_, _, name)| *name).collect();
        assert_eq!(names.len(), GLYPHS.len());
    }
}
