//! Agents' plugins in Library (ADR 0034, 0041): the Plugins tab, a plugin's page, and a plugin
//! skill's page, read-only but for the plugin page's Install, Update, and Uninstall, which run the
//! agent's own installer. Plugins come from the snapshot; a page reads its README or SKILL.md from the
//! engine when it opens.

mod commands;
mod install;
mod list;
mod page;
mod skill_page;
mod skill_row;

pub(super) use commands::{PluginRows, renamed};
pub(super) use install::PendingInstall;
pub(super) use list::read_error;

use super::NativeView;
use super::controls::agent_logo;
use super::route::Route;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::{AnyElement, App, Context, IntoElement, ParentElement, Styled, div, px};
use skillbinder_design::tokens::radius;
use skillbinder_design::{IconSize, Logo, icon};
use skillbinder_proto::{AppError, AppSnapshot, Plugin, PluginAgent, PluginId, PluginInstall};

impl NativeView {
    /// The plugin `id`, while the last read lists it or its open page keeps it (A9).
    pub(super) fn plugin(&self, id: &PluginId) -> Option<&Plugin> {
        self.snapshot
            .plugins
            .plugin(id)
            .or_else(|| self.plugin_rows.kept(id))
    }

    /// Reads the README of `route`'s plugin, or the SKILL.md of its plugin skill, off the GPUI
    /// thread. Leaving the page discards the result.
    pub(super) fn load_plugin_file(&mut self, route: &Route, cx: &mut Context<Self>) {
        let client = self.client.clone();
        let handle = match route.clone() {
            Route::Plugin(id) => client
                .runtime()
                .spawn(async move { client.preview_plugin(id).await }),
            Route::PluginSkill(id, slug) => client
                .runtime()
                .spawn(async move { client.preview_plugin_skill(id, slug).await }),
            _ => return,
        };
        let route = route.clone();
        self.skill_load = Some(cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(Ok(file)) => view.plugin_file = Some((route, file)),
                    Ok(Err(error)) => view.error = Some(error),
                    Err(_) => view.error = Some(AppError::storage()),
                }
                cx.notify();
            });
        }));
    }
}

/// The plugin agents among your agents, by name: the Agents card's rows.
fn chosen_plugin_agents(snapshot: &AppSnapshot) -> Vec<PluginAgent> {
    let mut agents: Vec<PluginAgent> = PluginAgent::ALL
        .into_iter()
        .filter(|agent| {
            snapshot
                .agents
                .iter()
                .any(|option| option.chosen && option.id == agent.id())
        })
        .collect();
    agents.sort_by_key(|agent| agent.name());
    agents
}

/// `agent`'s row's status on `plugin`'s page: its install's, or, when it lacks the plugin and
/// can't use it, "Not installed · Gemini CLI can't use this plugin" (P9).
fn agent_status(plugin: &Plugin, agent: PluginAgent) -> String {
    match plugin.install(agent) {
        None if plugin.cant_use.contains(&agent) => {
            format!("Not installed · {} can't use this plugin", agent.name())
        }
        install => install_status(install),
    }
}

/// An agent row's status: "Installed · 0.9.0", with "· Off" when the agent turned it off (P7),
/// or "Not installed".
fn install_status(install: Option<&PluginInstall>) -> String {
    let Some(install) = install else {
        return "Not installed".to_owned();
    };
    let mut status = "Installed".to_owned();
    if let Some(version) = &install.version {
        status.push_str(" · ");
        status.push_str(version);
    }
    if install.off {
        status.push_str(" · Off");
    }
    status
}

/// What an agent row's name says in its tooltip when the agent has another word for a plugin
/// (P5): "Qwen Code calls plugins extensions".
fn word_tip(agent: PluginAgent) -> Option<String> {
    let word = agent.word();
    (word != "plugin").then(|| format!("{} calls plugins {word}s", agent.name()))
}

/// "10 skills", or "1 skill".
fn skills_label(count: usize) -> String {
    let unit = if count == 1 { "skill" } else { "skills" };
    format!("{count} {unit}")
}

/// The logos of the agents that have `plugin` installed.
fn install_logos(plugin: &Plugin) -> Vec<Logo> {
    plugin
        .installs
        .iter()
        .map(|install| agent_logo(install.agent.id()))
        .collect()
}

/// The puzzle glyph on a `muted` tile `size` square, a plugin's mark.
fn plugin_tile(size: IconSize, tile: f32, cx: &App) -> AnyElement {
    h_flex()
        .flex_none()
        .size(px(tile))
        .justify_center()
        .rounded(px(radius::MD))
        .bg(cx.theme().muted)
        .text_color(cx.theme().muted_foreground)
        .child(icon("puzzle").with_size(size))
        .into_any_element()
}

/// A glyph and a label on one muted line, as a plugin's header names its source.
fn fact(glyph: &str, label: impl IntoElement, cx: &App) -> AnyElement {
    h_flex()
        .gap(px(skillbinder_design::tokens::space::XS))
        .text_color(cx.theme().muted_foreground)
        .child(icon(glyph).with_size(IconSize::Sm))
        .child(div().child(label))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skillbinder_proto::PluginAgent;

    fn install(version: Option<&str>, off: bool) -> PluginInstall {
        PluginInstall {
            agent: PluginAgent::ClaudeCode,
            version: version.map(str::to_owned),
            off,
        }
    }

    #[test]
    fn an_agent_row_says_installed_with_its_version_and_off() {
        assert_eq!(
            install_status(Some(&install(Some("0.9.0"), false))),
            "Installed · 0.9.0"
        );
        assert_eq!(
            install_status(Some(&install(Some("1.1.1"), true))),
            "Installed · 1.1.1 · Off"
        );
        assert_eq!(install_status(Some(&install(None, false))), "Installed");
        assert_eq!(install_status(None), "Not installed");
    }

    #[test]
    fn an_agent_that_cant_use_the_plugin_says_so() {
        let plugin = Plugin {
            id: PluginId("fstack".into()),
            name: "fstack".into(),
            description: String::new(),
            source: skillbinder_proto::PluginSource::Local,
            skills: Vec::new(),
            installs: vec![install(Some("0.9.0"), false)],
            no_source: Vec::new(),
            cant_use: vec![PluginAgent::GeminiCli],
            pinned: Vec::new(),
        };
        assert_eq!(
            agent_status(&plugin, PluginAgent::GeminiCli),
            "Not installed · Gemini CLI can't use this plugin"
        );
        assert_eq!(agent_status(&plugin, PluginAgent::Pi), "Not installed");
        assert_eq!(
            agent_status(&plugin, PluginAgent::ClaudeCode),
            "Installed · 0.9.0"
        );
    }

    #[test]
    fn an_agent_with_its_own_word_for_a_plugin_names_it() {
        assert_eq!(
            word_tip(PluginAgent::QwenCode).as_deref(),
            Some("Qwen Code calls plugins extensions")
        );
        assert_eq!(word_tip(PluginAgent::ClaudeCode), None);
    }

    #[test]
    fn skill_counts_read_as_words() {
        assert_eq!(skills_label(10), "10 skills");
        assert_eq!(skills_label(1), "1 skill");
        assert_eq!(skills_label(0), "0 skills");
    }
}
