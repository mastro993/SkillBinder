//! A place page's header in place of the breadcrumb: the place's glyph, its name in semibold, an
//! optional extra such as an avatar stack, a dot, then its folder in mono, muted, with home
//! shortened to `~`, truncating with an ellipsis.

use super::library_copies::shown_dir;
use super::skill_picker::Place;
use super::workspace_icons::menu_icon;
use super::{NativeView, Route};
use gpui_kit::component::h_flex;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px,
};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{IconSize, Text};

impl NativeView {
    /// The header's title slot: Library's folder tabs, Settings' section tabs, a place page's
    /// head, or the breadcrumb.
    pub(super) fn render_title(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        match &self.route {
            Route::Library => self.render_folder_tabs(window, cx),
            Route::Settings => self.render_settings_tabs(cx),
            Route::Workspace(id) => match self.workspace(id) {
                Some(workspace) => self.page_head(
                    menu_icon(workspace, cx),
                    workspace.name.clone(),
                    None,
                    &workspace.path,
                    cx,
                ),
                None => div().into_any_element(),
            },
            Route::Agent(id) => self.agent_head(&Place::Agent(id.clone()), cx),
            Route::Universal => self.agent_head(&Place::Universal, cx),
            _ => self.render_breadcrumb(cx).into_any_element(),
        }
    }

    /// `icon`, `name`, `extra`, a dot, and `path` on one line.
    pub(super) fn page_head(
        &self,
        icon: AnyElement,
        name: String,
        extra: Option<AnyElement>,
        path: &str,
        _cx: &Context<Self>,
    ) -> AnyElement {
        h_flex()
            .id("page-head")
            .min_w_0()
            .gap(px(space::MD))
            .child(
                h_flex()
                    .flex_none()
                    .size(px(IconSize::Lg.points()))
                    .justify_center()
                    .child(icon),
            )
            .child(
                Text::labeled("page-name", name)
                    .level(text::TITLE_MD)
                    .flex_none(),
            )
            .children(extra)
            .child(Text::new("·").level(text::TITLE_MD).muted().flex_none())
            .child(
                Text::labeled("page-path", shown_dir(path, &self.snapshot.home))
                    .level(text::MONO_SM)
                    .muted()
                    .min_w_0()
                    .truncate(),
            )
            .into_any_element()
    }
}
