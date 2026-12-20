//! Molecule. An empty state: a glyph in a 40-point `muted` square, one `title-sm` line, and an
//! optional action under it.

use crate::tokens::{icon as glyph, radius, space, text as style};
use rune::{El, Icon, col, el, icon, text};
use rune_kit::Kit;

/// The tile around the glyph: `3xl` and `md`.
const TILE: f32 = space::XXXL + space::MD;

/// Why a list shows nothing, and what to do about it: `icon` over `title`, then `action`, keyed
/// `key`. The title is a text keyed `{key}-title`.
pub fn empty_state(
    key: impl Into<String>,
    icon_art: &'static Icon,
    title: impl Into<String>,
    action: Option<El>,
    k: &Kit,
) -> El {
    let key = key.into();
    let tile = el()
        .size(TILE, TILE)
        .radius(radius::LG)
        .fill(k.c.hover)
        .center()
        .child(
            icon(icon_art, glyph::LG)
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    let title = text(title.into())
        .key(format!("{key}-title"))
        .font(style::TITLE_SM)
        .color(k.c.text_base);
    col()
        .w_full()
        .items_center()
        .gap(space::MD)
        .py(space::XXXL)
        .px(space::XL)
        .child(tile)
        .child(title)
        .children(action)
        .key(key)
}

#[cfg(test)]
mod tests {
    use super::{TILE, empty_state};
    use crate::icons::FOLDER;
    use crate::testing::drawn;
    use rune::{El, col, el};
    use rune_kit::{Button, Kit};

    fn both(k: &Kit) -> El {
        let add = Button::new("Add skill").build(k).key("add");
        col()
            .child(empty_state("bare", &FOLDER, "No skills match", None, k))
            .child(empty_state(
                "full",
                &FOLDER,
                "No skills in frontend",
                Some(add),
                k,
            ))
            .child(el())
    }

    #[test]
    fn it_reads_its_title_and_action_with_a_tile_for_the_glyph_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(both, dark);
            let text_of = |key: &str| {
                let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
                found.and_then(|e| e.text.clone())
            };
            assert_eq!(text_of("bare-title").as_deref(), Some("No skills match"));
            assert_eq!(
                text_of("full-title").as_deref(),
                Some("No skills in frontend")
            );
            let add = elements.iter().find(|e| e.key.as_deref() == Some("add"));
            assert_eq!(add.map(|e| e.role), Some("button"));
            let tiles = elements
                .iter()
                .filter(|e| e.rect[2] == TILE && e.rect[3] == TILE);
            assert_eq!(tiles.count(), 2, "one tile per state");
            let buttons = elements.iter().filter(|e| e.role == "button");
            assert_eq!(buttons.count(), 1, "only the full state has an action");
        }
    }
}
