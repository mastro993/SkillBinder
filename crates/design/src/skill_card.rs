//! Molecule. A skill's grid tile: a flat card holding the title line, the description in at most
//! two `caption` muted lines, and a footer at the tile's foot. Library's grid and Explore's
//! Trending lay tiles out on the `library` grid metrics. The caller keys the card, makes it
//! pressable, and sets its hover fill.

use crate::library::{TILE_GAP, TILE_MIN_HEIGHT, TILE_PADDING};
use crate::tokens::{opacity, radius, space, text as style};
use rune::{El, col, el, row, text};
use rune_kit::Kit;

/// The tile of one skill: `title`, drawn by the caller in `title-sm`, `description` clamped to
/// two lines with an ellipsis (a text keyed `description`), and `footer` at the foot, at least a
/// `control-md` high. `faded` draws the description at `opacity::INACTIVE`, as an inactive
/// skill's; the title fades itself.
pub fn skill_card(
    title: El,
    description: impl Into<String>,
    footer: El,
    faded: bool,
    k: &Kit,
) -> El {
    let description = text(description.into())
        .key("description")
        .font(style::CAPTION)
        .color(k.c.text_muted)
        .wrap()
        .max_lines(2)
        .min_w(0.0);
    let description = if faded {
        description.opacity(opacity::INACTIVE)
    } else {
        description
    };
    let footer = row()
        .items_center()
        .min_w(0.0)
        .min_h(space::CONTROL_MD)
        .pt(space::SM)
        .child(footer);
    col()
        .w_full()
        .min_w(0.0)
        .min_h(TILE_MIN_HEIGHT)
        .padding(TILE_PADDING)
        .gap(TILE_GAP)
        .radius(radius::LG)
        .fill(k.c.page)
        .border(1.0, k.c.border_base)
        .child(row().min_w(0.0).child(title))
        .child(description)
        .child(el().grow(1.0))
        .child(footer)
}

#[cfg(test)]
mod tests {
    use super::skill_card;
    use crate::library::TILE_MIN_HEIGHT;
    use crate::testing::drawn;
    use crate::tokens::{opacity, space};
    use rune::{El, col, text};
    use rune_kit::{Button, Kit};

    const LONG: &str = "Extracts text, tables, and form fields from PDF files, and fills them, \
        and signs them, and merges several of them into one document that reads well, and \
        splits one into many, and checks what each page holds.";

    fn card(k: &Kit, key: &str, faded: bool, description: &str) -> El {
        let title = text("pdf-tools").key(format!("{key}-title"));
        let footer = Button::new("Northwind Labs")
            .build(k)
            .key(format!("{key}-footer"));
        skill_card(title, description, footer, faded, k).key(key)
    }

    fn cards(k: &Kit) -> El {
        col()
            .w(240.0)
            .child(card(k, "long", false, LONG))
            .child(card(k, "short", true, "Short."))
    }

    #[test]
    fn a_tile_reads_its_title_description_and_footer_in_order_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(cards, dark);
            let find = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key));
            let top = |key: &str| find(key).map_or(f32::NAN, |e| e.rect[1]);
            assert!(top("short-title") < top("short-footer"));
            assert_eq!(find("short-footer").map(|e| e.role), Some("button"));
            let kept = elements
                .iter()
                .filter(|e| e.key.as_deref() == Some("description"));
            assert_eq!(kept.count(), 2, "one description per tile");
        }
    }

    #[test]
    fn a_tile_is_at_least_a_tile_high_with_its_footer_at_the_foot() {
        let elements = drawn(cards, false);
        let find = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key));
        let short = find("short").map(|e| e.rect);
        assert!(short.is_some_and(|r| r[3] >= TILE_MIN_HEIGHT));
        let (tile, footer) = (find("short"), find("short-footer"));
        let bottom = |e: Option<&rune::ElementInfo>| e.map_or(f32::NAN, |e| e.rect[1] + e.rect[3]);
        assert!(
            bottom(tile) - bottom(footer) <= space::LG + 1.0,
            "padding is all that is below"
        );
    }

    #[test]
    fn a_long_description_clamps_to_two_lines_and_only_a_faded_tile_dims_it() {
        let elements = drawn(cards, false);
        let description = |card: &str| {
            let tile = elements.iter().find(|e| e.key.as_deref() == Some(card));
            let inside = |e: &&rune::ElementInfo| {
                let under = tile.is_some_and(|tile| e.path.starts_with(&tile.path));
                under && e.key.as_deref() == Some("description")
            };
            elements.iter().find(inside)
        };
        let long = description("long");
        assert!(long.is_some_and(|e| e.truncate && e.text_cut), "clamped");
        assert_eq!(long.map(|e| e.opacity), Some(1.0));
        assert_eq!(
            description("short").map(|e| e.opacity),
            Some(opacity::INACTIVE)
        );
    }
}
