//! A plugin's page, one scroll (variant C): its header, the Agents card with each of your plugin
//! agents' status, its Skills, then its README rendered like a skill's SKILL.md. Read-only until
//! the slices that add Install, Update, and Uninstall.

use super::super::NativeView;
use super::super::controls::agent_logo;
use super::super::route::Route;
use super::super::skill_page::untrusted_markdown;
use super::{chosen_plugin_agents, fact, install_status, plugin_tile};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, text::MarkdownExtensions, v_flex};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{
    CardList, Chip, ChipVariant, IconSize, ListRow, SectionHeader, Text, icon,
};
use skillbinder_proto::{Plugin, PluginFile, PluginId, PluginSource, repository_url};

impl NativeView {
    pub(in super::super) fn render_plugin(
        &self,
        id: &PluginId,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(plugin) = self.plugin(id) else {
            return div().into_any_element();
        };
        v_flex()
            .gap(px(space::XXL))
            .child(header(plugin, cx))
            .child(self.agents_card(plugin))
            .child(self.skills_card(plugin, cx))
            .children(self.readme(id))
            .into_any_element()
    }

    /// Each of your plugin agents with its logo and whether it has the plugin.
    fn agents_card(&self, plugin: &Plugin) -> AnyElement {
        let rows = chosen_plugin_agents(&self.snapshot)
            .into_iter()
            .map(|agent| {
                ListRow::new(format!("plugin-agent-{}", agent.id()))
                    .leading(agent_logo(agent.id()).element(IconSize::Md, false))
                    .title(Text::labeled(
                        format!("plugin-agent-{}-name", agent.id()),
                        agent.name(),
                    ))
                    .subtitle(Text::labeled(
                        format!("plugin-agent-{}-status", agent.id()),
                        install_status(plugin.install(agent)),
                    ))
            });
        section(
            SectionHeader::new("plugin-agents-header", "Agents"),
            CardList::new("plugin-agents").rows(rows),
        )
    }

    /// The plugin's skills, each opening its page.
    fn skills_card(&self, plugin: &Plugin, cx: &mut Context<Self>) -> AnyElement {
        let rows: Vec<ListRow> = plugin
            .skills
            .iter()
            .map(|skill| {
                let open = Route::PluginSkill(plugin.id.clone(), skill.slug.clone());
                ListRow::new(format!("plugin-skill-{}", skill.slug))
                    .title(Text::new(skill.slug.clone()))
                    .subtitle(skill.description.clone())
                    .trailing(
                        div()
                            .text_color(cx.theme().muted_foreground)
                            .child(icon("chevron-right").with_size(IconSize::Sm)),
                    )
                    .hover(true)
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.navigate(open.clone(), window, cx);
                    }))
            })
            .collect();
        section(
            SectionHeader::new("plugin-skills-header", "Skills").count(rows.len()),
            CardList::new("plugin-skills")
                .rows(rows)
                .empty(Text::new("No skills").muted()),
        )
    }

    /// The README, once read; a plugin without one has no section.
    fn readme(&self, id: &PluginId) -> Option<AnyElement> {
        let (route, file) = self.plugin_file.as_ref()?;
        if route != &Route::Plugin(id.clone()) {
            return None;
        }
        let body = match file {
            PluginFile::Missing => return None,
            PluginFile::TooLarge => {
                Text::new("This README is larger than the 128 KiB preview limit.")
                    .muted()
                    .into_any_element()
            }
            PluginFile::Text(readme) => untrusted_markdown(
                format!("plugin-readme-{id}"),
                readme.clone(),
                MarkdownExtensions::default(),
            )
            .into_any_element(),
        };
        Some(section(
            SectionHeader::new("plugin-readme-header", "README"),
            body,
        ))
    }
}

/// `header` over `body`.
fn section(header: SectionHeader, body: impl IntoElement) -> AnyElement {
    v_flex()
        .gap(px(space::MD))
        .child(header)
        .child(body)
        .into_any_element()
}

/// The plugin's mark, name, description, source, repository link, and highest version.
fn header(plugin: &Plugin, cx: &Context<NativeView>) -> AnyElement {
    let source = match &plugin.source {
        PluginSource::Marketplace { name, .. } => Some(fact("package", name.clone(), cx)),
        PluginSource::Npm(package) => Some(fact("package", package.clone(), cx)),
        PluginSource::Local => Some(fact("folder", "Local", cx)),
        PluginSource::Git(_) => None,
    };
    let repository = plugin.source.repository().map(|repository| {
        let url = repository_url(repository);
        div()
            .id("plugin-repository")
            .cursor_pointer()
            .hover(|style| style.underline())
            .on_click(move |_, _, cx| cx.open_url(&url))
            .child(fact("github", repository.to_owned(), cx))
            .into_any_element()
    });
    let version = plugin.version().map(|version| {
        Chip::new(ChipVariant::Neutral)
            .child(version.to_owned())
            .into_any_element()
    });
    h_flex()
        .items_start()
        .gap(px(space::LG))
        .child(plugin_tile(IconSize::Lg, space::XXXL + space::MD, cx))
        .child(
            v_flex()
                .min_w_0()
                .gap(px(space::XS))
                .child(Text::labeled("plugin-name", plugin.name.clone()).level(text::TITLE_MD))
                .child(
                    Text::labeled("plugin-description", plugin.description.clone())
                        .level(text::BODY_SM)
                        .muted(),
                )
                .child(
                    text::CAPTION
                        .apply(h_flex())
                        .gap(px(space::LG))
                        .children(source)
                        .children(repository)
                        .children(version),
                ),
        )
        .into_any_element()
}
