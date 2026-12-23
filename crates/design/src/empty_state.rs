//! Molecule. An empty state: a glyph or logo in a 40-point `muted` square, one `title-sm` line,
//! an optional muted description, and an optional action under them.

use crate::tokens::{icon as glyph, radius, space, text as style};
use rune::{El, Icon, col, el, icon, text};
use rune_kit::Kit;

/// The tile around the glyph: `3xl` and `md`.
const TILE: f32 = space::XXXL + space::MD;

/// Why a list shows nothing, and what to do about it, keyed `key`. The title is a text keyed
/// `{key}-title`, the description one keyed `{key}-description`.
pub struct EmptyState {
    key: String,
    media: Media,
    title: String,
    description: Option<String>,
    action: Option<El>,
}

/// What the tile shows.
enum Media {
    /// A glyph in the muted ink.
    Icon(&'static Icon),
    /// The caller's own, such as an agent's logo.
    Own(El),
}

impl EmptyState {
    /// `title` under the glyph `art`.
    pub fn icon(key: impl Into<String>, art: &'static Icon, title: impl Into<String>) -> Self {
        Self::new(key.into(), Media::Icon(art), title.into())
    }

    /// `title` under `media`, which draws itself at the `lg` icon size.
    pub fn media(key: impl Into<String>, media: El, title: impl Into<String>) -> Self {
        Self::new(key.into(), Media::Own(media), title.into())
    }

    fn new(key: String, media: Media, title: String) -> Self {
        Self {
            key,
            media,
            title,
            description: None,
            action: None,
        }
    }

    /// A muted line under the title.
    pub fn description(self, description: impl Into<String>) -> Self {
        Self {
            description: Some(description.into()),
            ..self
        }
    }

    /// The action under the text, such as a button.
    pub fn action(self, action: El) -> Self {
        Self {
            action: Some(action),
            ..self
        }
    }

    /// Draws it centered, across its parent.
    pub fn build(self, k: &Kit) -> El {
        let Self {
            key,
            media,
            title,
            description,
            action,
        } = self;
        let media = match media {
            Media::Icon(art) => icon(art, glyph::LG).color(k.c.text_muted),
            Media::Own(media) => media,
        };
        let tile = el()
            .size(TILE, TILE)
            .radius(radius::LG)
            .fill(k.c.hover)
            .center()
            .child(media.a11y_hidden());
        let title = text(title)
            .key(format!("{key}-title"))
            .font(style::TITLE_SM)
            .color(k.c.text_base);
        let description = description.map(|line| {
            text(line)
                .key(format!("{key}-description"))
                .font(style::BODY_SM)
                .color(k.c.text_muted)
        });
        let lines = col()
            .items_center()
            .gap(space::SM)
            .child(title)
            .children(description);
        col()
            .w_full()
            .items_center()
            .gap(space::MD)
            .py(space::XXXL)
            .px(space::XL)
            .child(tile)
            .child(lines)
            .children(action)
            .key(key)
    }
}

#[cfg(test)]
mod tests {
    use super::{EmptyState, TILE};
    use crate::icons::FOLDER;
    use crate::testing::drawn;
    use rune::{El, col, text};
    use rune_kit::{Button, Kit};

    fn both(k: &Kit) -> El {
        let add = Button::new("Add skill").build(k).key("add");
        let logo = text("logo").key("own-media");
        let full = EmptyState::media("full", logo, "No skills in atlas-web")
            .description("No agents here yet")
            .action(add);
        col()
            .child(EmptyState::icon("bare", &FOLDER, "No skills match").build(k))
            .child(full.build(k))
    }

    #[test]
    fn it_reads_its_title_description_and_action_with_a_tile_for_its_media_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(both, dark);
            let find = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key));
            let text_of = |key: &str| find(key).and_then(|e| e.text.clone());
            assert_eq!(text_of("bare-title").as_deref(), Some("No skills match"));
            assert_eq!(text_of("bare-description"), None);
            let title = text_of("full-title");
            assert_eq!(title.as_deref(), Some("No skills in atlas-web"));
            let description = text_of("full-description");
            assert_eq!(description.as_deref(), Some("No agents here yet"));
            let is_tile = |e: &&rune::ElementInfo| e.rect[2] == TILE && e.rect[3] == TILE;
            let tiles: Vec<_> = elements.iter().filter(is_tile).collect();
            assert_eq!(tiles.len(), 2, "one tile per state");
            let own = find("own-media").map(|e| e.path.starts_with(&tiles[1].path));
            assert_eq!(own, Some(true), "the state's own media sits in its tile");
            let buttons = elements.iter().filter(|e| e.role == "button");
            assert_eq!(buttons.count(), 1, "only the full state has an action");
            let top = |key: &str| find(key).map_or(f32::NAN, |e| e.rect[1]);
            assert!(top("full-title") < top("full-description"));
            assert!(top("full-description") < top("add"));
        }
    }
}
