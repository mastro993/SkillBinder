//! A skill list's toolbar: the search field, sharing the free width with a flexible gap, then
//! the page's status segments with their counts and the Updates chip, the gap, and the List and
//! Grid segments. Library's segments are All, Active, and Inactive; a place page's are All, On
//! here, Not in library, and Ignored, and its found tools sit before List and Grid. Each kind of
//! page keeps its own filters for the session, every place page sharing one, and they combine
//! with the search. Below [`FOLD_SEGMENTS`] the segments fold into one menu button. List or Grid
//! is one choice for every page, kept across launches.

use super::super::NativeView;
use super::super::snapshot_query::{
    ActiveFilter, FilterCounts, ListCounts, ListModel, PlaceCounts, PlaceStatus,
};
use super::ListProfile;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Sizable, h_flex};
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use skillbinder_design::library::{FOLD_SEGMENTS, TOOLBAR_HEIGHT};
use skillbinder_design::tokens::space;
use skillbinder_design::{
    IconSize, SearchField, SegmentedFilter, Text, TextTone, ToggleChip, focus_ring, icon, tooltip,
};
use skillbinder_proto::LibraryView;

/// Library's All, Active, and Inactive filters, in the order of their segments.
const LIBRARY_SEGMENTS: [(ActiveFilter, &str); 3] = [
    (ActiveFilter::All, "All"),
    (ActiveFilter::Active, "Active"),
    (ActiveFilter::Inactive, "Inactive"),
];
/// A place page's filters, in the order of their segments (L4).
const PLACE_SEGMENTS: [(PlaceStatus, &str); 4] = [
    (PlaceStatus::All, "All"),
    (PlaceStatus::OnHere, "On here"),
    (PlaceStatus::NotInLibrary, "Not in library"),
    (PlaceStatus::Ignored, "Ignored"),
];
/// The List and Grid views, in the order of their segments, with their glyphs.
const VIEWS: [(LibraryView, &str, &str); 2] = [
    (LibraryView::List, "List", "list-view"),
    (LibraryView::Grid, "Grid", "grid-view"),
];
/// The gap between the filter segments and the Updates chip.
const FILTERS_GAP: f32 = space::SM;
/// The search field's starting width, before it grows into the toolbar's free space, and the
/// narrowest it shrinks to: layout measured from the approved Library prototype.
const SEARCH_BASIS: f32 = 120.;
const SEARCH_MIN: f32 = 100.;

/// Whose filters a toolbar's controls change.
#[derive(Clone, Copy)]
enum Filters {
    Library,
    Place,
}

impl Filters {
    /// The element id of the segments; the Updates chip's adds `-updates`.
    fn id(self) -> &'static str {
        match self {
            Self::Library => "library-filter",
            Self::Place => "place-filter",
        }
    }

    fn updates(self, view: &mut NativeView) -> &mut bool {
        match self {
            Self::Library => &mut view.library_filter.updates,
            Self::Place => &mut view.place_filter.updates,
        }
    }
}

impl NativeView {
    /// `profile`'s toolbar, its filters with `model`'s counts.
    pub(super) fn list_toolbar(
        &self,
        profile: &ListProfile<'_>,
        model: &ListModel<'_>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let search = SearchField::new("skill-list-search", &self.search)
            .flex_basis(px(SEARCH_BASIS))
            .flex_grow(1.)
            .flex_shrink(1.)
            .min_w(px(SEARCH_MIN));
        let folded = self.content_width(window) < FOLD_SEGMENTS;
        let toolbar = h_flex()
            .flex_none()
            .h(px(TOOLBAR_HEIGHT))
            .gap(px(space::MD))
            .child(search);
        let toolbar = match model.counts {
            ListCounts::Library(counts) => toolbar
                .child(self.library_filters(counts, folded, window, cx))
                .child(div().flex_1()),
            ListCounts::Place(counts) => toolbar
                .child(self.place_filters(counts, folded, window, cx))
                .child(div().flex_1())
                .children(profile.here().and_then(|here| self.found_tools(here, cx))),
        };
        toolbar.child(self.view_segments(cx)).into_any_element()
    }

    /// Library's All, Active, and Inactive segments, each with its count, then the Updates chip.
    fn library_filters(
        &self,
        counts: FilterCounts,
        folded: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let values = [counts.all, counts.active, counts.inactive];
        let chosen = self.library_filter.active;
        let segments = segments(&LIBRARY_SEGMENTS, values, chosen, Filters::Library, cx);
        h_flex()
            .flex_none()
            .gap(px(FILTERS_GAP))
            .child(segments.folded(folded))
            .child(self.updates_chip(Filters::Library, counts.updates, window, cx))
    }

    /// A place page's All, On here, Not in library, and Ignored segments, each with its count,
    /// then the Updates chip.
    fn place_filters(
        &self,
        counts: PlaceCounts,
        folded: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let values = [
            counts.all,
            counts.on_here,
            counts.not_in_library,
            counts.ignored,
        ];
        let chosen = self.place_filter.status;
        let segments = segments(&PLACE_SEGMENTS, values, chosen, Filters::Place, cx);
        h_flex()
            .flex_none()
            .gap(px(FILTERS_GAP))
            .child(segments.folded(folded))
            .child(self.updates_chip(Filters::Place, counts.updates, window, cx))
    }

    /// The Updates chip: a toggle chip holding the update glyph and how many skills have one,
    /// outlined while off and accent while on. Tab reaches it and Enter or Space toggles it; only
    /// focus that a key gave it shows Kit's focus ring.
    fn updates_chip(
        &self,
        filters: Filters,
        value: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = match filters {
            Filters::Library => self.library_filter.updates,
            Filters::Place => self.place_filter.updates,
        };
        let id = format!("{}-updates", filters.id());
        let focus = window
            .use_keyed_state(format!("{id}-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let toggle = cx.listener(move |view, _: &ClickEvent, window, cx| {
            let updates = filters.updates(view);
            *updates = !*updates;
            view.close_place_popover(window, cx);
            cx.notify();
        });
        let count = Text::labeled_count("count", value).tone(if on {
            TextTone::Default
        } else {
            TextTone::Muted
        });
        let chip = ToggleChip::new(id, on)
            .accessibility_label("Updates")
            .track_focus(&focus)
            .on_change(move |_, event, window, cx| toggle(event, window, cx))
            .h(px(TOOLBAR_HEIGHT))
            .child(icon("upload-circle").with_size(IconSize::Sm))
            .child(count)
            .tooltip(tooltip("Updates"));
        focus_ring(chip, &focus, window, cx).into_any_element()
    }

    /// The List and Grid segments; the choice is every page's, kept across launches.
    fn view_segments(&self, cx: &mut Context<Self>) -> AnyElement {
        let chosen = VIEWS
            .iter()
            .position(|(view, ..)| *view == self.library_view)
            .unwrap_or_default();
        let segments = VIEWS.map(|(_, label, icon)| {
            Tab::new()
                .aria_label(label)
                .icon(skillbinder_design::icon(icon))
                .cursor_pointer()
                .tooltip(tooltip(label))
        });
        TabBar::new("skill-list-view")
            .segmented()
            .flex_none()
            .selected_index(chosen)
            .children(segments)
            .on_click(cx.listener(|view, index: &usize, window, cx| {
                let Some(&(library_view, ..)) = VIEWS.get(*index) else {
                    return;
                };
                view.library_view = library_view;
                view.close_place_popover(window, cx);
                view.persist_preferences(cx);
                cx.notify();
            }))
            .into_any_element()
    }
}

/// The segments of `options`, each with its count of `values`, `chosen` selected; a choice sets
/// `filters`' status.
fn segments<T: StatusFilter, const N: usize>(
    options: &'static [(T, &'static str); N],
    values: [usize; N],
    chosen: T,
    filters: Filters,
    cx: &mut Context<NativeView>,
) -> SegmentedFilter {
    let index = options
        .iter()
        .position(|(status, _)| *status == chosen)
        .unwrap_or_default();
    let select = cx.listener(move |view, index: &usize, window, cx| {
        let Some(&(status, _)) = options.get(*index) else {
            return;
        };
        status.set(view);
        view.close_place_popover(window, cx);
        cx.notify();
    });
    let items = options
        .iter()
        .zip(values)
        .map(|(&(_, label), value)| (label, value));
    SegmentedFilter::new(filters.id(), items)
        .selected(index)
        .on_select(move |index, window, cx| select(&index, window, cx))
}

/// A status a toolbar's segments choose, which knows whose filter it sets.
trait StatusFilter: Copy + PartialEq + 'static {
    fn set(self, view: &mut NativeView);
}

impl StatusFilter for ActiveFilter {
    fn set(self, view: &mut NativeView) {
        view.library_filter.active = self;
    }
}

impl StatusFilter for PlaceStatus {
    fn set(self, view: &mut NativeView) {
        view.place_filter.status = self;
    }
}
