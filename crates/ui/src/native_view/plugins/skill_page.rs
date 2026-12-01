//! A plugin skill's own page (variant A): its name, description, a "From plugin" chip that opens
//! the plugin, and "Also in Library" when the library holds its slug (A15), then its front matter and SKILL.md as a library skill's page shows them. A
//! plugin skill is never a library skill, so the page has no activation, preset, or workspace
//! controls (A4).

use super::super::NativeView;
use super::super::route::Route;
use super::super::skill_page::untrusted_markdown;
use super::super::snapshot_query::library_twin;
use gpui_kit::component::{
    ActiveTheme, Sizable, h_flex,
    text::{FrontmatterPlugin, MarkdownExtensions},
    v_flex,
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{Chip, ChipVariant, IconSize, Text, icon};
use skillbinder_proto::{PluginFile, PluginId, SkillId};

impl NativeView {
    pub(in super::super) fn render_plugin_skill(
        &self,
        id: &PluginId,
        slug: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(plugin) = self.plugin(id) else {
            return div().into_any_element();
        };
        let skill = plugin.skills.iter().find(|skill| skill.slug == slug);
        let description = skill
            .map(|skill| skill.description.clone())
            .unwrap_or_default();
        let twin = skill.and_then(|skill| library_twin(&self.snapshot, skill).cloned());
        let open = Route::Plugin(id.clone());
        let from = format!("From plugin {}", plugin.name);
        let chip = div()
            .id("plugin-skill-from")
            .flex()
            .cursor_pointer()
            .on_click(cx.listener(move |view, _, window, cx| {
                view.navigate(open.clone(), window, cx);
            }))
            .child(
                Chip::new(ChipVariant::Outline)
                    .child(icon("puzzle").with_size(IconSize::Xs))
                    .child(Text::labeled("plugin-skill-from-label", from)),
            );
        v_flex()
            .gap(px(space::XL))
            .child(
                v_flex()
                    .gap(px(space::SM))
                    .items_start()
                    .child(
                        Text::labeled("plugin-skill-name", slug.to_owned()).level(text::TITLE_MD),
                    )
                    .child(
                        Text::labeled("plugin-skill-description", description)
                            .level(text::BODY_SM)
                            .muted(),
                    )
                    .child(
                        h_flex()
                            .gap(px(space::SM))
                            .child(chip)
                            .children(twin.map(|twin| also_in_library(twin, cx))),
                    ),
            )
            .child(self.plugin_skill_file(id, slug, cx))
            .into_any_element()
    }

    /// The skill's SKILL.md with its front matter as a table, once read.
    fn plugin_skill_file(&self, id: &PluginId, slug: &str, cx: &Context<Self>) -> AnyElement {
        let route = Route::PluginSkill(id.clone(), slug.to_owned());
        let Some((_, file)) = self
            .plugin_file
            .as_ref()
            .filter(|(shown, _)| shown == &route)
        else {
            return div().into_any_element();
        };
        let unavailable = |message: &str| {
            div()
                .text_color(cx.theme().muted_foreground)
                .child(message.to_owned())
                .into_any_element()
        };
        match file {
            PluginFile::Text(skill_md) => untrusted_markdown(
                format!("plugin-skill-{id}-{slug}"),
                skill_md.clone(),
                MarkdownExtensions::default()
                    .frontmatter()
                    .plugin(FrontmatterPlugin::new()),
            )
            .into_any_element(),
            PluginFile::TooLarge => {
                unavailable("This file is larger than the 128 KiB preview limit.")
            }
            PluginFile::Missing => unavailable("This skill's SKILL.md is missing."),
        }
    }
}

/// The outline chip "Also in Library", which opens Library on All skills scrolled to the library
/// skill `id` of the same slug.
fn also_in_library(id: SkillId, cx: &mut Context<NativeView>) -> AnyElement {
    div()
        .id("plugin-skill-also-in-library")
        .flex()
        .cursor_pointer()
        .on_click(cx.listener(move |view, _, window, cx| {
            view.show_in_library(id.clone(), window, cx);
        }))
        .child(
            Chip::new(ChipVariant::Outline)
                .child(icon("libraries").with_size(IconSize::Xs))
                .child(Text::labeled(
                    "plugin-skill-also-in-library-label",
                    "Also in Library",
                )),
        )
        .into_any_element()
}
