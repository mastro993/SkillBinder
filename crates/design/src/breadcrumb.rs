//! Molecule. A page header's breadcrumb: links to the pages above, muted, then the current page's
//! title in `title-sm`, parted by chevrons. The title gives way first and truncates.

use crate::icons::ARROW_RIGHT;
use crate::tokens::{icon as glyph, space, text as style};
use rune::{El, icon, row, text};
use rune_kit::{Kit, Link, LinkVariant};

/// A link to a page above the current one, keyed `key`; `open` shows it.
pub fn crumb<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    open: impl Fn(&mut S) + 'static,
    k: &Kit,
) -> El {
    Link::new(label)
        .variant(LinkVariant::Muted)
        .font(style::BODY_MD)
        .on_press(open)
        .build(k)
        .key(key.into())
}

/// The `above` crumbs in order, then the current page's `title`.
pub fn breadcrumb(above: impl IntoIterator<Item = El>, title: impl Into<String>, k: &Kit) -> El {
    let chevron = || {
        icon(&ARROW_RIGHT, glyph::SM)
            .color(k.c.text_muted)
            .a11y_hidden()
    };
    let current = text(title.into())
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .truncate()
        .min_w(0.0);
    let links = above.into_iter().flat_map(|link| [link, chevron()]);
    row()
        .role("navigation")
        .label("Breadcrumb")
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .children(links)
        .child(current)
}

#[cfg(test)]
mod tests {
    use super::{breadcrumb, crumb};
    use crate::kit::kit;
    use crate::testing::window;
    use rune::Runtime;

    /// A page under Library and Plugins, on a state that keeps the page last opened.
    fn page(dark: bool) -> Runtime<&'static str> {
        window(
            || "feature-design",
            |_, cx| {
                let k = kit(cx.system_dark());
                let library = crumb("library", "Library", |s: &mut &str| *s = "Library", &k);
                let plugins = crumb("plugins", "Plugins", |s: &mut &str| *s = "Plugins", &k);
                breadcrumb([library, plugins], "feature-design", &k)
            },
            dark,
        )
    }

    #[test]
    fn the_pages_above_are_links_before_the_title_in_both_modes() {
        for dark in [false, true] {
            let elements = page(dark).elements();
            let read = |role: &str| -> Vec<_> {
                let of_role = elements.iter().filter(|e| e.role == role);
                of_role.filter_map(|e| e.accessible_name.clone()).collect()
            };
            assert_eq!(read("navigation"), ["Breadcrumb"]);
            assert_eq!(read("link"), ["Library", "Plugins"]);
            assert_eq!(
                read("text").last().map(String::as_str),
                Some("feature-design")
            );
        }
    }

    #[test]
    fn a_crumb_opens_its_page() {
        let mut rt = page(false);
        rt.click("plugins");
        assert_eq!(rt.state, "Plugins");
    }
}
