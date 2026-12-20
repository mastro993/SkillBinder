//! Library's toolbar, which stays put over the list: the search, the All, Active, and Inactive
//! segments and the Updates chip with their counts, then List or Grid at the end. On a narrow
//! page the segments fold into one button, "Show: <segment>", whose menu picks a segment. A
//! filter or layout change closes the place popover. Filters last the session; the layout is
//! saved to preferences.

use super::{LibraryPage, Menu, close_menu, page};
use crate::snapshot_query::{ActiveFilter, FilterCounts};
use crate::state::State;
use rune::{El, Tx, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Kit, Menu as KitMenu, MenuItem, SegmentedControl, TextInput,
};
use skillbinder_design::icons::{ARROW_DOWN, GRID_VIEW, LIST_VIEW, SEARCH, UPLOAD_CIRCLE};
use skillbinder_design::library::{SEARCH_MIN_WIDTH, TOOLBAR_HEIGHT};
use skillbinder_design::toggle_chip::ToggleChip;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::LibraryView;

const SEGMENTS: [(&str, ActiveFilter); 3] = [
    ("All", ActiveFilter::All),
    ("Active", ActiveFilter::Active),
    ("Inactive", ActiveFilter::Inactive),
];
const SEGMENT_KEYS: [&str; 3] = [
    "library-filter-all",
    "library-filter-active",
    "library-filter-inactive",
];
const LAYOUTS: [(&str, LibraryView); 2] =
    [("List", LibraryView::List), ("Grid", LibraryView::Grid)];

/// What the toolbar shows.
pub(super) struct Bar<'a> {
    pub shown: &'a LibraryPage,
    pub counts: FilterCounts,
    pub layout: LibraryView,
    /// The page is too narrow for the segments, which fold into one menu.
    pub folded: bool,
}

pub(super) fn view(bar: &Bar, k: &Kit, layer: &mut Vec<El>) -> El {
    let search = TextInput::new(&bar.shown.search)
        .placeholder("Search skills")
        .label("Search")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(None)
        .on_edit_opt(|s: &mut State| page(s).map(|page| &mut page.search))
        .build(k)
        .key("skill-list-search")
        .grow(1.0)
        .min_w(SEARCH_MIN_WIDTH);
    let toolbar = row()
        .key("skill-list-toolbar")
        .w_full()
        .h(TOOLBAR_HEIGHT)
        .gap(space::MD)
        .items_center()
        .child(search);
    let segments = match bar.folded {
        true => folded(bar, k, layer),
        false => segments(bar, k),
    };
    toolbar
        .child(segments)
        .child(updates(bar, k))
        .child(el().grow(1.0))
        .child(layouts(bar.layout, k))
}

fn count(counts: FilterCounts, filter: ActiveFilter) -> usize {
    match filter {
        ActiveFilter::All => counts.all,
        ActiveFilter::Active => counts.active,
        ActiveFilter::Inactive => counts.inactive,
    }
}

fn segments(bar: &Bar, k: &Kit) -> El {
    let labels = SEGMENTS.map(|(label, _)| label);
    let chosen = SEGMENTS
        .iter()
        .position(|(_, filter)| *filter == bar.shown.filter.active);
    // Fit: Kit's default width splits 232 points evenly, which cuts "Inactive" and its count.
    let mut control = SegmentedControl::new(&labels, chosen)
        .fit()
        .key("library-filter")
        .label("Filter skills")
        .on_pick(|s: &mut State, index: usize, _: &mut Tx| pick_segment(s, SEGMENTS[index].1));
    for (index, (_, filter)) in SEGMENTS.iter().enumerate() {
        let counted = text(count(bar.counts, *filter).to_string())
            .key(format!("library-filter-count-{index}"))
            .font(style::CAPTION)
            .color(k.c.text_muted);
        control = control
            .segment_key(index, SEGMENT_KEYS[index])
            .trailing(index, counted);
    }
    control.build(k)
}

fn updates(bar: &Bar, k: &Kit) -> El {
    let on = bar.shown.filter.updates;
    let ink = match on {
        true => skillbinder_design::chip::ChipTone::Accent.ink(k),
        false => k.c.text_muted,
    };
    ToggleChip::new("library-filter-updates", on)
        .label("Updates")
        .help("Updates")
        .child(icon(&UPLOAD_CIRCLE, glyph::SM).color(ink))
        .child(
            text(bar.counts.updates.to_string())
                .key("library-filter-updates-count")
                .font(style::CAPTION)
                .color(ink),
        )
        .on_press(toggle_updates)
        .build(k)
}

fn layouts(layout: LibraryView, k: &Kit) -> El {
    let chosen = LAYOUTS.iter().position(|(_, shown)| *shown == layout);
    SegmentedControl::icons_only(&[("List", &LIST_VIEW), ("Grid", &GRID_VIEW)], chosen)
        .key("skill-list-view")
        .label("Layout")
        .help(0, "List")
        .help(1, "Grid")
        .segment_key(0, "skill-list-view-list")
        .segment_key(1, "skill-list-view-grid")
        .on_pick(|s: &mut State, index: usize, _: &mut Tx| pick_layout(s, LAYOUTS[index].1))
        .build(k)
}

/// The segments folded into one outline button reading the chosen segment and its count, named
/// "Show: <segment>", whose menu lists every segment with its count and checks the chosen one.
fn folded(bar: &Bar, k: &Kit, layer: &mut Vec<El>) -> El {
    let filter = bar.shown.filter;
    let (label, segment) = SEGMENTS
        .iter()
        .find(|(_, segment)| *segment == filter.active)
        .copied()
        .unwrap_or(SEGMENTS[0]);
    let trailing = row()
        .gap(space::XS)
        .items_center()
        .child(
            text(count(bar.counts, segment).to_string())
                .key("library-filters-count")
                .font(style::CAPTION)
                .color(k.c.text_muted),
        )
        .child(icon(&ARROW_DOWN, glyph::SM).color(k.c.text_muted));
    let trigger = Button::new(label)
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .trailing(trailing)
        .on_press(|s: &mut State| {
            if let Some(page) = page(s) {
                page.menu = Some(Menu::Filters);
            }
        })
        .build(k)
        .key("library-filters")
        .label(format!("Show: {label}"));
    let mut menu = KitMenu::new("library-filters-menu")
        .trigger(trigger)
        .open(matches!(bar.shown.menu, Some(Menu::Filters)));
    for (label, segment) in SEGMENTS {
        let counted = format!("{label}  {}", count(bar.counts, segment));
        menu = menu.item(
            MenuItem::new(counted)
                .key(format!("library-filters-{}", label.to_lowercase()))
                .radio(filter.active == segment)
                .on_select(move |s: &mut State| pick_segment(s, segment)),
        );
    }
    menu.on_close(close_menu).build(k, layer)
}

fn pick_segment(s: &mut State, segment: ActiveFilter) {
    if let Some(page) = page(s) {
        page.filter.active = segment;
        page.popover = None;
        page.menu = None;
    }
}

fn toggle_updates(s: &mut State) {
    if let Some(page) = page(s) {
        page.filter.updates = !page.filter.updates;
        page.popover = None;
        page.menu = None;
    }
}

/// Shows `layout` at once and saves it to preferences in the background when it differs from the
/// layout shown, so switching back before an earlier save lands still stores the last pick. A
/// refused save shows in the error notice, and the layout saved before shows again.
fn pick_layout(s: &mut State, layout: LibraryView) {
    let mut preferences = s.snapshot.preferences.clone();
    let Some(page) = page(s) else {
        return;
    };
    let shown = page.layout.unwrap_or(preferences.library_view);
    page.layout = Some(layout);
    page.popover = None;
    page.menu = None;
    if shown == layout {
        return;
    }
    preferences.library_view = layout;
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        if let Err(error) = client.save_preferences(preferences).await {
            app.update(move |s, _| {
                if let Some(window) = &mut s.window {
                    window.pages.library.layout = None;
                    window.error = Some(error);
                }
            });
        }
    });
}
