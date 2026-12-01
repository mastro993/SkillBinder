//! A split button's halves, their names and states, and its menu, drawn in a GPUI test window.

use super::SplitButton;
use crate::test_window::{Drawn, node, read};
use crate::{Button, ButtonVariant, MenuItem};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Role, Styled, TestAppContext, Window, div, px,
};

/// A primary split button whose halves record what they run, with a menu of From library…,
/// an Import row disabled while `found` is false, a separator, and Ignore all found.
struct Split {
    found: bool,
    inactive: bool,
    ran: Vec<&'static str>,
}

impl Split {
    fn new(found: bool, inactive: bool) -> Self {
        Self {
            found,
            inactive,
            ran: Vec::new(),
        }
    }
}

impl Render for Split {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let found = self.found;
        let run = move |name: &'static str| {
            let view = view.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                view.update(cx, |split, cx| {
                    split.ran.push(name);
                    cx.notify();
                })
            }
        };
        let action = Button::new("add")
            .primary()
            .small()
            .label("Add skill")
            .on_click({
                let run = run("add");
                move |_, window, cx| run(window, cx)
            });
        let split = SplitButton::new("split", action)
            .inactive(self.inactive)
            .menu("More ways to add", move |_, _| {
                vec![
                    MenuItem::new("from-library", "From library…").on_select(run("library")),
                    MenuItem::new("import", "Import found…")
                        .disabled(!found)
                        .on_select(run("import")),
                    MenuItem::separator(),
                    MenuItem::new("ignore", "Ignore all found").on_select(run("ignore")),
                ]
            });
        // Away from the window's edges, so the menu is placed where it asks to be.
        div().flex().p(px(200.)).child(split)
    }
}

#[gpui_kit::test]
fn the_action_half_runs_its_action_and_the_menu_half_is_named_apart(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| Split::new(true, false));
    let frame = drawn.frame(cx);
    assert_eq!(
        read(&frame, "add"),
        (Role::Button, Some("Add skill".into()), false)
    );
    assert_eq!(
        read(&frame, "split-menu"),
        (Role::Button, Some("More ways to add".into()), false)
    );
    drawn.step(cx, |window, cx| window.click("add", cx));
    assert_eq!(cx.read(|cx| drawn.view.read(cx).ran.clone()), ["add"]);
}

#[gpui_kit::test]
fn the_menu_half_opens_the_menu_and_a_row_runs_its_choice(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| Split::new(false, false));
    drawn.step(cx, |window, cx| window.click("split-menu", cx));
    let frame = drawn.frame(cx);
    assert_eq!(
        read(&frame, "menu-item-from-library"),
        (Role::MenuItem, Some("From library…".into()), false)
    );
    assert_eq!(
        read(&frame, "menu-item-import"),
        (Role::MenuItem, Some("Import found…".into()), true),
        "a disabled row reads disabled"
    );
    drawn.step(cx, |window, cx| window.click("menu-item-import", cx));
    assert!(cx.read(|cx| drawn.view.read(cx).ran.is_empty()));
    drawn.step(cx, |window, cx| window.click("menu-item-ignore", cx));
    assert_eq!(cx.read(|cx| drawn.view.read(cx).ran.clone()), ["ignore"]);
    let frame = drawn.frame(cx);
    assert!(
        node(&frame, "menu-item-ignore").is_none(),
        "choosing a row closes the menu"
    );
}

#[gpui_kit::test]
fn the_menu_opens_below_the_menu_half_lined_up_with_its_trailing_edge(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| Split::new(true, false));
    drawn.step(cx, |window, cx| window.click("split-menu", cx));
    let frame = drawn.frame(cx);
    let bounds = |id: &str| {
        node(&frame, id)
            .unwrap_or_else(|| panic!("the bridge has no {id}"))
            .bounds()
    };
    let (half, row) = (bounds("split-menu"), bounds("menu-item-from-library"));
    assert!(row.top() > half.bottom(), "{row:?} opens below {half:?}");
    assert!(row.right() <= half.right(), "{row:?} ends by {half:?}");
    assert!(row.left() < half.left(), "{row:?} reaches left of {half:?}");
}

#[gpui_kit::test]
fn an_inactive_split_button_disables_both_halves_and_opens_no_menu(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| Split::new(true, true));
    let frame = drawn.frame(cx);
    assert!(read(&frame, "add").2, "the action half is disabled");
    assert!(read(&frame, "split-menu").2, "the menu half is disabled");
    drawn.step(cx, |window, cx| window.click("split-menu", cx));
    let frame = drawn.frame(cx);
    assert!(node(&frame, "menu-item-from-library").is_none());
}

#[gpui_kit::test]
fn each_variant_draws_both_halves_at_the_buttons_height(cx: &mut TestAppContext) {
    let drawn = Drawn::show(cx, |_, _| {
        let split = |variant: ButtonVariant, small: bool| {
            let name = format!("{variant:?}-{small}");
            let action = Button::new(format!("{name}-action"))
                .variant(variant)
                .label("Add skill");
            let action = if small { action.small() } else { action };
            SplitButton::new(name, action).menu("More", |_, _| Vec::new())
        };
        div()
            .children(ButtonVariant::ALL.map(|variant| split(variant, true)))
            .children(ButtonVariant::ALL.map(|variant| split(variant, false)))
            .into_any_element()
    });
    let frame = drawn.frame(cx);
    for variant in ButtonVariant::ALL {
        for (small, height) in [(true, 24.), (false, 32.)] {
            let name = format!("{variant:?}-{small}");
            for half in [format!("{name}-action"), format!("{name}-menu")] {
                let drawn = node(&frame, &half).map(|node| node.bounds().size.height);
                assert_eq!(drawn, Some(gpui_kit::px(height)), "{half}");
            }
        }
    }
}
