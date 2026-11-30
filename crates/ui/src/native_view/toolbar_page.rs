//! The frame of Explore and the pages on the skill list: a fixed toolbar over the page's scrolling
//! content.

use super::NativeView;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Stateful, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use skillbinder_design::ScrollFades;
use skillbinder_design::page::{COLUMN, GAP, GUTTER};

impl NativeView {
    /// `toolbar`, if any, stays put while `content` scrolls under it, fading at an edge it
    /// continues past.
    /// The scroll area spans the page column, so its scrollbar sits at the column's edge, and the
    /// gutter pads the content inside it, widened to center content [`COLUMN`] wide.
    pub(super) fn toolbar_page(
        &self,
        toolbar: impl IntoIterator<Item = AnyElement>,
        content: Stateful<gpui_kit::Div>,
        scrollbar: &'static str,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let inset = GUTTER + (self.page_width(window) - self.content_width(window)) / 2.;
        let toolbar: Vec<AnyElement> = toolbar.into_iter().collect();
        v_flex()
            .size_full()
            .pt(px(GUTTER))
            .gap(px(GAP))
            .when(!toolbar.is_empty(), |page| {
                page.child(
                    v_flex()
                        .flex_none()
                        .px(px(inset))
                        .gap(px(GAP))
                        .children(toolbar),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        content
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.content_scroll.handle)
                            .px(px(inset))
                            .pb(px(GUTTER)),
                    )
                    .child(ScrollFades::new(
                        &self.content_scroll.handle,
                        cx.theme().background,
                    ))
                    .child(self.content_scroll.scrollbar(scrollbar, px(0.), cx)),
            )
            .into_any_element()
    }

    /// The content's width: the page column inside its gutter, at most [`COLUMN`].
    pub(super) fn content_width(&self, window: &Window) -> f32 {
        self.page_width(window).min(COLUMN)
    }

    /// The page column beside the sidebar, less the gutter on each side.
    fn page_width(&self, window: &Window) -> f32 {
        let sidebar = if self.sidebar_collapsed {
            0.
        } else {
            self.sidebar_width
        };
        f32::from(window.viewport_size().width) - sidebar - 2. * GUTTER
    }
}
