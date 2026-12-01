//! A button that opens a menu: a press, or Enter or Space, opens the rows its caller builds just
//! below the button, lined up with its leading or trailing edge; the button shows selected while
//! its menu is open, and focus returns to it when the menu closes.

use super::{MenuItem, OpenMenu};
use crate::{Button, PopoverPanel};
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, ClickEvent, ElementId, FocusHandle, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, ParentElement, Pixels, SharedString, Styled, Window,
    canvas, div, point, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// Builds a menu's rows each time it opens.
pub(crate) type Items = Rc<dyn Fn(&mut Window, &mut App) -> Vec<MenuItem>>;

/// Which edge of its button a menu lines up with.
#[derive(Clone, Copy)]
pub(crate) enum MenuEdge {
    Leading,
    Trailing,
}

/// A button's open menu, kept while the button is drawn, the focus the button returns to, and
/// where the button was last drawn.
struct Trigger {
    menu: Option<OpenMenu>,
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

/// Makes the button `id` open the rows `items` builds below it, lined up with its `edge`,
/// returning it with its open menu, which the caller draws beside it.
pub(crate) fn menu_button(
    id: &ElementId,
    button: Button,
    items: Items,
    edge: MenuEdge,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Option<AnyElement>) {
    let trigger = window.use_keyed_state((id.clone(), "menu"), cx, |_, cx| Trigger {
        menu: None,
        focus: cx.focus_handle(),
        bounds: Rc::default(),
    });
    let (open, focus, bounds) = {
        let trigger = trigger.read(cx);
        let open = trigger
            .menu
            .as_ref()
            .map(|menu| menu.render().into_any_element());
        (open, trigger.focus.clone(), trigger.bounds.clone())
    };
    let owner = SharedString::from(id.to_string());
    let drawn = bounds.clone();
    let opener = Rc::new(move |window: &mut Window, cx: &mut App| {
        let rows = items(window, cx);
        let owner = owner.clone();
        let below = drawn.get().bottom() + px(PopoverPanel::OFFSET);
        let (corner, position) = match edge {
            MenuEdge::Leading => (Anchor::TopLeft, point(drawn.get().left(), below)),
            MenuEdge::Trailing => (Anchor::TopRight, point(drawn.get().right(), below)),
        };
        trigger.update(cx, |trigger, cx| {
            let focus = trigger.focus.clone();
            let menu = OpenMenu::new(
                owner,
                rows,
                position,
                focus,
                window,
                cx,
                |trigger: &mut Trigger| &mut trigger.menu,
            );
            trigger.menu = Some(menu.corner(corner, cx));
        });
    });
    let on_key = opener.clone();
    let button = button
        .track_focus(&focus)
        .selected(open.is_some())
        .on_click(move |event: &ClickEvent, window, cx| {
            if event.is_keyboard() {
                on_key(window, cx);
            }
        })
        .on_mouse_down(MouseButton::Left, move |_: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            opener(window, cx);
        });
    // Where the button is drawn, so the menu opens below it.
    let recorder = canvas(move |drawn, _, _| bounds.set(drawn), |_, (), _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full();
    let anchored = div().relative().flex_none().child(button).child(recorder);
    (anchored.into_any_element(), open)
}
