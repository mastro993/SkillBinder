//! The toolbar over a skill list, which stays put: the search, the page's segments and the
//! Updates chip with their counts, then List or Grid at the end. On a narrow page the segments
//! fold into one button, "Show: <segment>", whose menu picks a segment. A filter or layout
//! change closes the place popover. A page's filters last the session; the layout is saved to
//! preferences.

use super::{Fit, SkillList, list};
use crate::pages::{Menu, close_menu, open_menu};
use crate::place_popover;
use crate::preferences;
use crate::state::State;
use rune::{El, Tx, el, icon, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, Kit, Menu as KitMenu, MenuItem, SegmentedControl, TextInput,
};
use skillbinder_design::chip::ChipTone;
use skillbinder_design::icons::{ARROW_DOWN, GRID_VIEW, LIST_VIEW, SEARCH, UPLOAD_CIRCLE};
use skillbinder_design::library::{SEARCH_MIN_WIDTH, TOOLBAR_HEIGHT};
use skillbinder_design::toggle_chip::ToggleChip;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::LibraryView;

const LAYOUTS: [(&str, LibraryView); 2] =
    [("List", LibraryView::List), ("Grid", LibraryView::Grid)];

/// One segment of a page's status filter.
pub(crate) struct Segment {
    pub label: &'static str,
    /// What its key ends in.
    pub name: &'static str,
    /// How many entries it would show.
    pub count: usize,
}

/// The filters of the page the toolbar is on.
pub(crate) struct Filters {
    /// The key of the segments, which the chip's and the folded menu's keys start with.
    pub key: &'static str,
    pub segments: Vec<Segment>,
    pub chosen: usize,
    pub pick: fn(&mut State, usize),
    /// Whether the page lists only skills with an update, and how many it would show then.
    pub updates: (bool, usize),
    pub toggle_updates: fn(&mut State),
}

pub(crate) fn view(
    shown: &SkillList,
    fit: Fit,
    filters: &Filters,
    menu: Option<&Menu>,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let search = TextInput::new(&shown.search)
        .placeholder("Search skills")
        .label("Search")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(None)
        .on_edit_opt(|s: &mut State| list(s).map(|list| &mut list.search))
        .build(k)
        .key("skill-list-search")
        .grow(1.0)
        .min_w(SEARCH_MIN_WIDTH);
    let segments = match fit.folded {
        true => folded(filters, menu, k, layer),
        false => segments(filters, k),
    };
    row()
        .key("skill-list-toolbar")
        .w_full()
        .h(TOOLBAR_HEIGHT)
        .gap(space::MD)
        .items_center()
        .child(search)
        .child(segments)
        .child(updates(filters, k))
        .child(el().grow(1.0))
        .child(layouts(fit.layout, k))
}

fn segments(filters: &Filters, k: &Kit) -> El {
    let labels: Vec<&str> = filters.segments.iter().map(|s| s.label).collect();
    let pick = filters.pick;
    // Fit: Kit's default width splits 232 points evenly, which cuts "Inactive" and its count.
    let mut control = SegmentedControl::new(&labels, Some(filters.chosen))
        .fit()
        .key(filters.key)
        .label("Filter skills")
        .on_pick(move |s: &mut State, index: usize, _: &mut Tx| {
            filtered(s, |s| pick(s, index));
        });
    for (index, segment) in filters.segments.iter().enumerate() {
        let counted = text(segment.count.to_string())
            .key(format!("{}-count-{index}", filters.key))
            .font(style::CAPTION)
            .color(k.c.text_muted);
        control = control
            .segment_key(index, format!("{}-{}", filters.key, segment.name))
            .trailing(index, counted);
    }
    control.build(k)
}

fn updates(filters: &Filters, k: &Kit) -> El {
    let (on, count) = filters.updates;
    let ink = match on {
        true => ChipTone::Accent.ink(k),
        false => k.c.text_muted,
    };
    let toggle = filters.toggle_updates;
    ToggleChip::new(format!("{}-updates", filters.key), on)
        .label("Updates")
        .help("Updates")
        .child(icon(&UPLOAD_CIRCLE, glyph::SM).color(ink))
        .child(
            text(count.to_string())
                .key(format!("{}-updates-count", filters.key))
                .font(style::CAPTION)
                .color(ink),
        )
        .on_press(move |s: &mut State| filtered(s, toggle))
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
fn folded(filters: &Filters, menu: Option<&Menu>, k: &Kit, layer: &mut Vec<El>) -> El {
    let key = format!("{}s", filters.key);
    let chosen = filters.segments.get(filters.chosen);
    let (label, count) = chosen.map_or(("", 0), |segment| (segment.label, segment.count));
    let trailing = row()
        .gap(space::XS)
        .items_center()
        .child(
            text(count.to_string())
                .key(format!("{key}-count"))
                .font(style::CAPTION)
                .color(k.c.text_muted),
        )
        .child(icon(&ARROW_DOWN, glyph::SM).color(k.c.text_muted));
    let trigger = Button::new(label)
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .trailing(trailing)
        .on_press(|s: &mut State| open_menu(s, Menu::Filters))
        .build(k)
        .key(key.clone())
        .label(format!("Show: {label}"));
    let mut shown = KitMenu::new(format!("{key}-menu"))
        .trigger(trigger)
        .open(matches!(menu, Some(Menu::Filters)));
    let pick = filters.pick;
    for (index, segment) in filters.segments.iter().enumerate() {
        shown = shown.item(
            MenuItem::new(format!("{}  {}", segment.label, segment.count))
                .key(format!("{key}-{}", segment.name))
                .radio(index == filters.chosen)
                .on_select(move |s: &mut State| filtered(s, |s| pick(s, index))),
        );
    }
    shown.on_close(close_menu).build(k, layer)
}

/// Runs `change` on the page's filters, closing the menu and the place popover over the list.
fn filtered(s: &mut State, change: impl FnOnce(&mut State)) {
    change(s);
    close_menu(s);
    place_popover::close(s);
}

/// Shows `layout` at once and saves it to preferences in the background when it differs from the
/// layout shown, so switching back before an earlier save lands still stores the last pick. A
/// refused save shows in the error notice, and the layout saved before shows again.
fn pick_layout(s: &mut State, layout: LibraryView) {
    place_popover::close(s);
    close_menu(s);
    let stored = s.snapshot.preferences.library_view;
    let Some(shown) = list(s) else {
        return;
    };
    let before = shown.picked.unwrap_or(stored);
    shown.picked = Some(layout);
    if before == layout {
        return;
    }
    let refused = |s: &mut State| {
        if let Some(shown) = list(s) {
            shown.picked = None;
        }
    };
    preferences::save(s, |preferences| preferences.library_view = layout, refused);
}
