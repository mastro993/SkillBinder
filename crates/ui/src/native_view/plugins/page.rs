//! A plugin's page, one scroll (variant C): its header, the Agents card with each of your plugin
//! agents' status with Update and Uninstall where an agent has it and Install where it doesn't,
//! its Skills, then its README rendered like a skill's SKILL.md.

use super::super::controls::agent_logo;
use super::super::route::Route;
use super::super::skill_page::untrusted_markdown;
use super::super::{DialogState, NativeView};
use super::{agent_status, chosen_plugin_agents, fact, plugin_tile, word_tip};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, text::MarkdownExtensions, v_flex};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{
    Button, CardList, Chip, ChipVariant, IconSize, ListRow, SectionHeader, Status, Text, TextTone,
    icon, tooltip,
};
use skillbinder_proto::{
    Plugin, PluginAction, PluginAgent, PluginChange, PluginFile, PluginId, PluginSource,
    repository_url,
};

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
            .child(self.agents_card(plugin, cx))
            .child(self.skills_card(plugin, cx))
            .children(self.readme(id))
            .into_any_element()
    }

    /// Each of your plugin agents with its logo, whether it has the plugin, its Install, Update,
    /// and Uninstall, and the error its last command left.
    fn agents_card(&self, plugin: &Plugin, cx: &mut Context<Self>) -> AnyElement {
        let rows = chosen_plugin_agents(&self.snapshot)
            .into_iter()
            .map(|agent| {
                let id = format!("plugin-agent-{}", agent.id());
                let error = self.plugin_rows.error(&plugin.id, agent).map(|error| {
                    Text::labeled(format!("{id}-error"), error.clone())
                        .level(text::CAPTION)
                        .tone(TextTone::Status(Status::Danger.text()))
                });
                let row = ListRow::new(id.clone())
                    .leading(agent_logo(agent.id()).element(IconSize::Md, false))
                    .title(agent_name(agent, &id))
                    .subtitle(Text::labeled(
                        format!("{id}-status"),
                        agent_status(plugin, agent),
                    ))
                    .children(error);
                // A page kept after the plugin's last Uninstall offers nothing to install (A9),
                // and an agent that can't use the plugin has no Install (P9).
                let listed = self.snapshot.plugins.plugin(&plugin.id).is_some();
                let usable = !plugin.cant_use.contains(&agent);
                match plugin.install(agent) {
                    Some(_) => row.trailing(self.agent_buttons(plugin, agent, cx)),
                    None if listed && usable => {
                        row.trailing(self.install_button(plugin, agent, cx))
                    }
                    None => row,
                }
            });
        section(
            SectionHeader::new("plugin-agents-header", "Agents"),
            CardList::new("plugin-agents").rows(rows),
        )
    }

    /// An installed row's Update, while it is behind (P8), and Uninstall, which asks first (A1).
    /// The running command's button turns; the agent's others wait.
    fn agent_buttons(
        &self,
        plugin: &Plugin,
        agent: PluginAgent,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = format!("plugin-agent-{}", agent.id());
        let running = self.plugin_rows.running(&plugin.id, agent);
        let busy = self.plugin_rows.busy(agent);
        let update = plugin.behind(agent).then(|| {
            let change = PluginChange {
                plugin: plugin.id.clone(),
                agent,
                action: PluginAction::Update,
                confirmed: None,
            };
            Button::new(format!("{id}-update"))
                .small()
                .label("Update")
                .accessibility_label(format!("Update {} in {}", plugin.name, agent.name()))
                .loading(running == Some(PluginAction::Update))
                .inactive(busy)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.change_plugin(change.clone(), cx);
                }))
        });
        let target = plugin.id.clone();
        let uninstall = Button::new(format!("{id}-uninstall"))
            .small()
            .label("Uninstall")
            .accessibility_label(format!("Uninstall {} from {}", plugin.name, agent.name()))
            .loading(running == Some(PluginAction::Uninstall))
            .inactive(busy)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.dialog = DialogState::UninstallPlugin(target.clone(), agent);
                cx.notify();
            }));
        h_flex()
            .gap(px(space::MD))
            .children(update)
            .child(uninstall)
            .into_any_element()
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

/// An agent row's name, with the agent's own word for a plugin in its tooltip when it has
/// another (P5).
fn agent_name(agent: PluginAgent, id: &str) -> AnyElement {
    let name = Text::labeled(format!("{id}-name"), agent.name());
    match word_tip(agent) {
        Some(tip) => div()
            .id(format!("{id}-word"))
            .child(name)
            .tooltip(tooltip(tip))
            .into_any_element(),
        None => name.into_any_element(),
    }
}
