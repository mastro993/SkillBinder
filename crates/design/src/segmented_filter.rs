//! Molecule: a segmented filter, Kit's segmented tab bar whose segments each read a label and
//! the count of what it keeps. Folded, for a toolbar too narrow for the segments, it is one
//! button reading the chosen segment, its count, and a chevron, whose menu ([`OpenMenu`]) picks
//! a segment.

use crate::tokens::{space, text};
use crate::{Button, IconSize, MenuItem, OpenMenu, Text, icon};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Sizable, h_flex};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Point, Refineable, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, px,
};
use std::rc::Rc;

/// Runs with the index of the segment a click chose.
type Select = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One choice among filters, such as All, Active, and Inactive, each with its count.
#[derive(IntoElement)]
pub struct SegmentedFilter {
    id: ElementId,
    style: StyleRefinement,
    items: Vec<(SharedString, usize)>,
    selected: usize,
    folded: bool,
    on_select: Option<Select>,
}

impl SegmentedFilter {
    /// The filter `id` with a segment per `(label, count)` of `items`, the first chosen.
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = (impl Into<SharedString>, usize)>,
    ) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            items: items
                .into_iter()
                .map(|(label, count)| (label.into(), count))
                .collect(),
            selected: 0,
            folded: false,
            on_select: None,
        }
    }

    /// Chooses the segment at `index`.
    pub fn selected(self, selected: usize) -> Self {
        Self { selected, ..self }
    }

    /// Folds the segments into one menu button, for a toolbar too narrow for them.
    pub fn folded(self, folded: bool) -> Self {
        Self { folded, ..self }
    }

    /// Runs `select` with the index of the segment a click chose.
    pub fn on_select(self, select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        Self {
            on_select: Some(Rc::new(select)),
            ..self
        }
    }
}

impl Styled for SegmentedFilter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SegmentedFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.folded {
            return self.render_folded(window, cx);
        }
        let segments = self.items.into_iter().map(|(label, count)| {
            Tab::new()
                .aria_label(label.clone())
                .cursor_pointer()
                .child(Text::new(label).level(text::LABEL_SM))
                .child(Text::labeled_count("count", count).ml(px(space::XS)))
        });
        let mut bar = TabBar::new(self.id)
            .segmented()
            .flex_none()
            .selected_index(self.selected)
            .children(segments);
        if let Some(select) = self.on_select {
            bar = bar.on_click(move |index: &usize, window, cx| select(*index, window, cx));
        }
        bar.style().refine(&self.style);
        bar.into_any_element()
    }
}

/// A folded filter's menu, kept while the filter is drawn, and the focus its button returns to.
struct Fold {
    menu: Option<OpenMenu>,
    focus: FocusHandle,
}

impl SegmentedFilter {
    /// One button reading the chosen segment, its count, and a chevron, opening the menu of every
    /// segment on a press, or on Enter or Space.
    fn render_folded(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let fold = window.use_keyed_state((self.id.clone(), "fold"), cx, |_, cx| Fold {
            menu: None,
            focus: cx.focus_handle(),
        });
        let (label, count) = self.items.get(self.selected).cloned().unwrap_or_default();
        let (open, focus) = {
            let fold = fold.read(cx);
            (fold.menu.as_ref().map(OpenMenu::render), fold.focus.clone())
        };
        let owner = SharedString::from(self.id.to_string());
        let items: Rc<[(SharedString, usize)]> = self.items.into();
        let opener = Rc::new({
            let (selected, select) = (self.selected, self.on_select);
            move |position: Point<Pixels>, window: &mut Window, cx: &mut App| {
                let rows = menu_items(&owner, &items, selected, select.as_ref());
                let owner = owner.clone();
                fold.update(cx, |fold, cx| {
                    let focus = fold.focus.clone();
                    fold.menu = Some(OpenMenu::new(
                        owner,
                        rows,
                        position,
                        focus,
                        window,
                        cx,
                        |fold: &mut Fold| &mut fold.menu,
                    ));
                });
            }
        });
        let on_key = opener.clone();
        let mut button = Button::new(self.id)
            .accessibility_label(format!("Show: {label}"))
            .track_focus(&focus)
            .selected(open.is_some())
            .child(Text::new(label).level(text::LABEL_SM))
            .child(Text::labeled_count("count", count).ml(px(space::XS)))
            .child(icon("arrow-down").with_size(IconSize::Xs))
            .on_click(move |event: &ClickEvent, window, cx| {
                if event.is_keyboard() {
                    on_key(event.position(), window, cx);
                }
            })
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    opener(event.position, window, cx);
                },
            );
        button.style().refine(&self.style);
        h_flex().child(button).children(open).into_any_element()
    }
}

/// A row per segment of `items`, the `selected` one checked, each reading its count and running
/// `select` with its index. A row's element is `menu-item-<owner>-<index>`.
fn menu_items(
    owner: &str,
    items: &[(SharedString, usize)],
    selected: usize,
    select: Option<&Select>,
) -> Vec<MenuItem> {
    items
        .iter()
        .enumerate()
        .map(|(index, (label, count))| {
            let row = MenuItem::new(format!("{owner}-{index}"), label.clone())
                .count(*count)
                .checked(index == selected);
            match select.cloned() {
                Some(select) => row.on_select(move |window, cx| select(index, window, cx)),
                None => row,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
