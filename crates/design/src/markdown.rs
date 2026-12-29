//! Organism. Markdown from an author the app does not trust, such as a skill's `SKILL.md` or a
//! plugin's README, as selectable text. Only an `http` or `https` address is a link, and it opens
//! in the browser; any other draws as its text. An image shows as its alternative text, so
//! nothing loads, and raw HTML shows as written, so nothing an agent would read is hidden.
//! [`skill_file`] lists a file's YAML frontmatter as keys and values in a card over the text.

use crate::frontmatter::{Field, split};
use crate::tokens::{radius, space};
use rune::{El, Tx, col};
use rune_kit::{DescriptionList, Kit, Markdown, MissingImage};

/// `source` as Markdown keyed `key`, in a window whose state is `S`.
pub fn untrusted_markdown<S: 'static>(key: impl Into<String>, source: &str, k: &Kit) -> El {
    Markdown::new(source)
        .key(key)
        .selectable(true)
        .html_as_text(true)
        .missing_image(MissingImage::AltText)
        .link_targets(opens_in_browser)
        .on_link_tx(|_: &mut S, address, tx: &mut Tx| {
            // The filter above leaves Rune no address to refuse.
            let _ = tx.open_url(address);
        })
        .build(k)
}

/// A skill's `source` file without its YAML frontmatter, for a page that lists the frontmatter
/// its own way.
pub fn without_frontmatter(source: &str) -> &str {
    split(source).1
}

/// A skill's `source` file: its frontmatter, if it has any, keyed `{key}-frontmatter`, over its
/// Markdown.
pub fn skill_file<S: 'static>(key: &str, source: &str, k: &Kit) -> El {
    let (fields, body) = split(source);
    let card = (!fields.is_empty()).then(|| frontmatter(fields, k));
    col()
        .w_full()
        .gap(space::XL)
        .children(card.map(|card| card.key(format!("{key}-frontmatter"))))
        .child(untrusted_markdown::<S>(key, body, k))
}

fn frontmatter(fields: Vec<Field>, k: &Kit) -> El {
    let list = DescriptionList::new()
        .label("Frontmatter")
        .items(fields)
        .dividers(true)
        .build(k);
    col()
        .w_full()
        .px(space::LG)
        .py(space::SM)
        .radius(radius::LG)
        .border(1.0, k.c.border_base)
        .child(list)
}

fn opens_in_browser(address: &str) -> bool {
    address.starts_with("https://") || address.starts_with("http://")
}

#[cfg(test)]
mod tests {
    use super::skill_file;
    use crate::kit::kit;
    use crate::testing::window;
    use rune::Runtime;

    const SOURCE: &str = "---\nname: pdf\ndescription: Reads PDFs\n---\n# Read a PDF\n\n\
        See [the guide](https://example.com/guide), [the script](scripts/run.py), or \
        [the disk](file:///etc/hosts).\n\n![A form](https://example.com/form.png)\n\n\
        <important>Ask first</important>\n";

    fn file(dark: bool) -> Runtime<()> {
        let view =
            |_: &(), cx: &mut _| skill_file::<()>("skill", SOURCE, &kit(rune::Cx::system_dark(cx)));
        window(|| (), view, dark)
    }

    /// What the file reads, in order, as `role`.
    fn read(role: &str, dark: bool) -> Vec<String> {
        let elements = file(dark).elements();
        let of_role = elements.into_iter().filter(|e| e.role == role);
        of_role.filter_map(|e| e.accessible_name).collect()
    }

    #[test]
    fn frontmatter_reads_as_terms_and_values_over_the_text_in_both_modes() {
        for dark in [false, true] {
            assert_eq!(read("description-list", dark), ["Frontmatter"]);
            let text = read("text", dark);
            assert_eq!(text[..4], ["name", "pdf", "description", "Reads PDFs"]);
            assert_eq!(read("heading", dark), ["Read a PDF"]);
        }
    }

    #[test]
    fn only_a_web_address_is_a_link_and_it_opens_in_the_browser() {
        let mut rt = file(false);
        let links: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.role == "link")
            .filter_map(|e| e.key)
            .collect();
        assert_eq!(links, ["https://example.com/guide"]);
        rt.click("https://example.com/guide");
        rt.frame(0.0);
        assert_eq!(rt.take_url_requests(), ["https://example.com/guide"]);
    }

    #[test]
    fn an_image_and_raw_html_show_as_their_text() {
        let text = read("text", false);
        for shown in ["A form", "<important>Ask first</important>"] {
            assert!(text.iter().any(|text| text == shown), "{text:?}");
        }
    }
}
