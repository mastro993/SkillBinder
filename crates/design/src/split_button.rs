//! Molecule: a split button, an action joined to a menu. Kit's `DropdownButton` draws the action
//! half; its own menu half opens Kit's `PopupMenu`, so the menu half is a `Button` with a chevron,
//! its leading corners square, opening the design's [`Menu`](crate::menu) below it, lined up
//! with its trailing edge. A
//! filled variant draws a line between the halves in its pressed fill.

use crate::menu::{Items, MenuEdge, menu_button};
use crate::tokens::space;
use crate::{Button, ButtonSize, ButtonVariant, IconSize, MenuItem, icon};
use gpui_kit::component::button::DropdownButton;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex};
use gpui_kit::{
    App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, div, px,
};
use std::rc::Rc;

/// An action button and a menu button, joined, such as Add skill with its other ways to add.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    action: Button,
    menu: Option<(SharedString, Items)>,
    inactive: bool,
}

impl SplitButton {
    /// The split button `id`, whose action half is `action` and whose menu half takes its
    /// variant and size. The menu half's element is `<id>-menu`.
    pub fn new(id: impl Into<ElementId>, action: Button) -> Self {
        Self {
            id: id.into(),
            action,
            menu: None,
            inactive: false,
        }
    }

    /// The menu half, named and explained by `label`, opening the rows `items` builds.
    pub fn menu(
        self,
        label: impl Into<SharedString>,
        items: impl Fn(&mut Window, &mut App) -> Vec<MenuItem> + 'static,
    ) -> Self {
        Self {
            menu: Some((label.into(), Rc::new(items))),
            ..self
        }
    }

    /// Disables both halves, so neither runs its action nor opens the menu.
    pub fn inactive(self, inactive: bool) -> Self {
        Self { inactive, ..self }
    }
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (variant, size) = self.action.kind();
        let action = if self.inactive {
            self.action.inactive(true)
        } else {
            self.action
        };
        let line = (!self.inactive)
            .then(|| divider(variant, cx))
            .flatten()
            .map(|color| div().w_px().h(px(height(size))).bg(color));
        let mut menu = None;
        let half = self.menu.map(|(label, items)| {
            let half = Button::new(SharedString::from(format!("{}-menu", self.id)))
                .variant(variant)
                .button_size(size)
                .accessibility_label(label.clone())
                .tooltip(label)
                .inactive(self.inactive)
                .child(icon("arrow-down").with_size(IconSize::Xs))
                .px(px(space::XS))
                .rounded_tl(px(0.))
                .rounded_bl(px(0.))
                .border_l(px(0.));
            if self.inactive {
                return half.into_any_element();
            }
            let (half, open) = menu_button(&self.id, half, items, MenuEdge::Trailing, window, cx);
            menu = open;
            half
        });
        h_flex()
            .id(self.id.clone())
            .flex_none()
            .child(
                DropdownButton::new((self.id, "split"))
                    .button(action.into_kit())
                    .disabled(self.inactive),
            )
            .children(line)
            .children(half)
            .children(menu)
    }
}

/// The line between a filled variant's halves: its pressed fill.
fn divider(variant: ButtonVariant, cx: &App) -> Option<Hsla> {
    let theme = cx.theme();
    match variant {
        ButtonVariant::Primary => Some(theme.primary_active),
        ButtonVariant::Danger => Some(theme.danger_active),
        ButtonVariant::Secondary | ButtonVariant::Ghost => None,
    }
}

/// How tall a button of `size` is.
fn height(size: ButtonSize) -> f32 {
    match size {
        ButtonSize::Sm => space::CONTROL_SM,
        ButtonSize::Md => space::CONTROL_MD,
    }
}

#[cfg(test)]
mod tests;
