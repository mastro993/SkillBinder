//! Atom. A section header: a `caption-sm` muted label with an optional trailing action, such as
//! the placement popover's "Your agents" or "Workspaces", or after a glyph, such as Explore's
//! Trending. Its container sets its padding.

use crate::tokens::{icon as glyph, space, text as style};
use rune::{El, Icon, icon, row, text};
use rune_kit::Kit;

/// The header reading `title`, a text keyed `key`, then `action` at the end of the row.
pub fn section_header(
    key: impl Into<String>,
    title: impl Into<String>,
    action: Option<El>,
    k: &Kit,
) -> El {
    header(None, key.into(), title.into(), action, k)
}

/// [`section_header`] with the glyph `art` before its title.
pub fn glyph_section_header(
    key: impl Into<String>,
    art: &'static Icon,
    title: impl Into<String>,
    action: Option<El>,
    k: &Kit,
) -> El {
    let mark = icon(art, glyph::SM).color(k.c.text_muted).a11y_hidden();
    header(Some(mark), key.into(), title.into(), action, k).gap(space::MD)
}

fn header(mark: Option<El>, key: String, title: String, action: Option<El>, k: &Kit) -> El {
    let label = text(title)
        .key(key)
        .font(style::CAPTION_SM)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0)
        .grow(1.0);
    row()
        .w_full()
        .items_center()
        .gap(space::XS)
        .children(mark)
        .child(label)
        .children(action)
}

#[cfg(test)]
mod tests {
    use super::{glyph_section_header, section_header};
    use crate::icons::FIRE;
    use crate::kit::kit;
    use crate::testing::drawn;
    use rune::col;
    use rune_kit::{Button, Kit};

    fn headers(k: &Kit) -> rune::El {
        let add = Button::new("Add").build(k).key("add");
        col()
            .child(section_header("plain", "Workspaces", None, k))
            .child(section_header("acted", "Your agents", Some(add), k))
            .child(glyph_section_header("marked", &FIRE, "Trending", None, k))
    }

    #[test]
    fn a_header_reads_its_label_in_the_muted_tone_before_its_action_in_both_modes() {
        for dark in [false, true] {
            let k = kit(dark);
            let elements = drawn(headers, dark);
            let find = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key));
            let plain = find("plain");
            assert_eq!(plain.and_then(|e| e.text.as_deref()), Some("Workspaces"));
            assert_eq!(plain.and_then(|e| e.text_color), Some(k.c.text_muted));
            let acted = find("acted");
            assert_eq!(acted.and_then(|e| e.text.as_deref()), Some("Your agents"));
            let left = |e: Option<&rune::ElementInfo>| e.map_or(f32::NAN, |e| e.rect[0]);
            assert!(left(acted) < left(find("add")), "the action trails");
            assert_eq!(find("add").map(|e| e.role), Some("button"));
            let marked = find("marked");
            assert_eq!(marked.and_then(|e| e.text.as_deref()), Some("Trending"));
            assert!(left(plain) < left(marked), "the glyph leads");
        }
    }
}
