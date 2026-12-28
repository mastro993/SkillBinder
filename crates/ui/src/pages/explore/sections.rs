//! Explore's sections: Trending cards and Popular creators chips, skeletons while the catalog
//! first loads, or one line with Retry when there is no catalog to show; then Your repositories,
//! which are kept on this device, so they show without a catalog (C4).

use super::cards::{card, creator_chip, skeleton_card, skeleton_chip};
use super::query::{TRENDING, popular_creators, trending};
use super::{ExplorePage, repositories};
use crate::state::State;
use rune::{El, Icon, col, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::explore::{CHIP_GAP, SECTION_GAP};
use skillbinder_design::icons::{CLOUD, FIRE, PEOPLE};
use skillbinder_design::library::{GRID_GAP, GRID_MIN};
use skillbinder_design::page;
use skillbinder_design::section_header::glyph_section_header;
use skillbinder_proto::CatalogState;

/// How many chips stand in for creators while the catalog first loads.
const SKELETON_CHIPS: usize = 4;

pub(super) fn view(s: &State, shown: &ExplorePage, k: &Kit) -> El {
    let explore = &s.snapshot.explore;
    let mut catalog = Vec::new();
    match (&explore.catalog, explore.state) {
        (Some(catalog_shown), _) => {
            let cards = trending(catalog_shown)
                .iter()
                .map(|skill| card(s, skill, k));
            catalog.push(trending_section(cards.collect(), k));
            let creators = popular_creators(catalog_shown);
            let chips = creators.iter().map(|ranked| creator_chip(s, ranked, k));
            catalog.push(creators_section(chips.collect(), k));
        }
        (None, CatalogState::Loading) => {
            let cards = (0..TRENDING).map(|index| skeleton_card(index, k));
            catalog.push(trending_section(cards.collect(), k));
            let chips = (0..SKELETON_CHIPS).map(|index| skeleton_chip(index, k));
            catalog.push(creators_section(chips.collect(), k));
        }
        (None, CatalogState::Offline | CatalogState::Unavailable) => catalog.push(unreachable(k)),
        // The catalog line says what to do.
        (None, CatalogState::Outdated | CatalogState::Ready) => {}
    }
    col()
        .key("explore-sections")
        .w_full()
        .gap(page::GAP)
        .children(catalog)
        .child(repositories::view(s, shown, k))
}

fn trending_section(cards: Vec<El>, k: &Kit) -> El {
    let grid = col()
        .w_full()
        .auto_fill_columns(GRID_MIN)
        .gap(GRID_GAP)
        .children(cards);
    section("explore-trending", &FIRE, "Trending", None, grid, k)
}

fn creators_section(chips: Vec<El>, k: &Kit) -> El {
    let rail = row()
        .key("explore-creators")
        .w_full()
        .gap(CHIP_GAP)
        .scroll_x()
        .children(chips);
    section(
        "explore-popular",
        &PEOPLE,
        "Popular creators",
        None,
        rail,
        k,
    )
}

/// A section keyed `key`: its glyph and name, with an optional action at their end, over
/// `content`.
pub(super) fn section(
    key: &str,
    art: &'static Icon,
    name: &str,
    action: Option<El>,
    content: El,
    k: &Kit,
) -> El {
    let header = glyph_section_header(format!("{key}-header"), art, name, action, k);
    col()
        .key(key)
        .w_full()
        .gap(SECTION_GAP)
        .child(header)
        .child(content)
}

/// With no catalog cached and none fetched: one line and Retry, in place of both sections.
fn unreachable(k: &Kit) -> El {
    let retry = Button::new("Retry")
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .on_press(|s: &mut State| s.svc.client.refresh_catalog())
        .build(k)
        .key("explore-retry");
    let title = "Couldn't load the catalog";
    EmptyState::icon("explore-unreachable", &CLOUD, title)
        .action(retry)
        .build(k)
}

/// The key of the first Trending card, for a native check to press.
#[cfg(feature = "native-test")]
pub(crate) fn first_card(snapshot: &skillbinder_proto::AppSnapshot) -> Option<String> {
    let first = trending(snapshot.explore.catalog.as_ref()?).first()?;
    Some(super::cards::card_key(super::query::Found::Skill(first)))
}
