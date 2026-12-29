//! The detail dialog's sidebar: flat cards for About (the creator, the repository, and the
//! installs), Files, and Details, the rest of SKILL.md's front matter. Whitespace, not a rule,
//! parts the sidebar from the page.

use super::files;
use crate::dialogs::close;
use crate::pages::explore::cards::{caption, creator_avatar, installs, skeleton_line};
use crate::pages::explore::query::{
    Found, Source, browser_url, creator_of, front_matter_label, repository_glyph,
};
use crate::pages::explore::{git_missing, pick};
use crate::state::State;
use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, DescriptionList, DescriptionListLayout, Kit};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::explore::{DETAIL_CARD_PADDING, SECTION_GAP, SOURCE_AVATAR};
use skillbinder_design::section_header::section_header;
use skillbinder_design::tokens::{radius, space, text as style};
use skillbinder_proto::{
    CatalogPreview, FrontMatterField, FrontMatterValue, PreviewState, SkillSource, owner_repo,
};

/// How many skeleton lines stand in for the file list, each this share of the card's width.
const SKELETON_FILES: [(i32, i32); 3] = [(3, 5); 3];

/// About: the creator, which narrows Explore to them; the repository, which opens in the
/// browser; and its installs, which one of your repositories' skills has none of.
pub(super) fn about(s: &State, found: Found, k: &Kit) -> El {
    let catalog = s.snapshot.explore.catalog.as_deref();
    let creator = match found {
        Found::Skill(skill) => catalog.and_then(|catalog| creator_of(catalog, skill)),
        Found::Result(_) => None,
    };
    let creator = creator.map(|creator| {
        let source = Source::Creator(creator.id.clone());
        let narrow = move |s: &mut State, tx: &mut Tx| {
            close(s);
            pick(s, Some(source.clone()), tx);
        };
        link(&creator.name)
            .leading(creator_avatar(s, creator, SOURCE_AVATAR, k))
            .on_press(narrow)
            .build(k)
            .key("explore-detail-creator")
    });
    // A ghost button's padding would inset its text from the card's other lines; pulling the
    // buttons out by it lines them up, the hover fill in the padding.
    let links = col()
        .w_full()
        .items_start()
        .gap(space::XS)
        .ml(-space::MD)
        .children(creator)
        .child(repository(found, k));
    let body = col()
        .w_full()
        .items_start()
        .gap(space::XS)
        .child(links)
        .children(installs(found, k));
    side_card("about", "About", None, [body], k)
}

/// A small ghost button reading `label`.
fn link(label: &str) -> Button {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
}

fn repository(found: Found, k: &Kit) -> El {
    let page = match found {
        Found::Skill(skill) => browser_url(&skill.source),
        Found::Result(result) => browser_url(&SkillSource {
            url: result.url.clone(),
            reference: None,
            path: String::new(),
        }),
    };
    let button = link(&owner_repo(found.url()))
        .icon(repository_glyph(found.url()))
        .help("Open in browser")
        .aria_disabled(page.is_none());
    let button = match page {
        Some(page) => button.on_press(move |_: &mut State, tx: &mut Tx| {
            let _ = tx.open_url(&page);
        }),
        None => button,
    };
    button.build(k).key("explore-detail-repository")
}

/// "Files" with its count over the tree once the preview loaded, or skeleton lines while it
/// loads or its folder is looked for; none once it can't load, or without Git.
pub(super) fn files_card(s: &State, preview: Option<&PreviewState>, k: &Kit) -> Option<El> {
    if git_missing(s) {
        return None;
    }
    match preview {
        Some(PreviewState::Loaded(preview)) => {
            let count = caption(preview.files.len().to_string(), k);
            let tree = files::view(s, preview, k);
            Some(side_card("files", "Files", Some(count), [tree], k))
        }
        Some(PreviewState::Loading) | None => Some(loading_files(k)),
        Some(PreviewState::Failed | PreviewState::NotFound | PreviewState::NeedsGit) => None,
    }
}

fn loading_files(k: &Kit) -> El {
    let lines = SKELETON_FILES.map(|share| skeleton_line(share, k));
    side_card("files", "Files", None, lines, k)
}

/// Details: SKILL.md's front matter fields other than its name and description, each under its
/// label, a list as chips; none shows no card.
pub(super) fn details(preview: &CatalogPreview, k: &Kit) -> Option<El> {
    if preview.front_matter.is_empty() {
        return None;
    }
    let list = DescriptionList::new()
        .label("Details")
        .layout(DescriptionListLayout::Stacked);
    let fields = preview.front_matter.iter();
    let list = fields.fold(list, |list, FrontMatterField { key, value }| {
        let label = front_matter_label(key);
        match value {
            FrontMatterValue::Text(value) => list.item(label, value.as_str()),
            FrontMatterValue::List(items) => {
                let chips = items.iter().map(|item| {
                    let word = text(item.as_str())
                        .font(style::MONO_SM)
                        .color(ChipTone::Neutral.ink(k));
                    chip(ChipTone::Neutral, [word], k)
                });
                let chips = row().w_full().flex_wrap().gap(space::XS).children(chips);
                list.item_el(label, chips)
            }
        }
    });
    Some(side_card("details", "Details", None, [list.build(k)], k))
}

/// The flat card `name`, titled `title` with an optional `count`, over `content`.
fn side_card(
    name: &str,
    title: &str,
    count: Option<El>,
    content: impl IntoIterator<Item = El>,
    k: &Kit,
) -> El {
    let key = format!("explore-detail-{name}");
    let header = section_header(format!("{key}-header"), title, count, k);
    col()
        .key(key)
        .w_full()
        .gap(SECTION_GAP)
        .padding(DETAIL_CARD_PADDING)
        .radius(radius::LG)
        .border(1.0, k.c.border_base)
        .child(header)
        .children(content)
}
