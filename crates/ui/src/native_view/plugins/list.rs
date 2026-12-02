//! Library's Plugins tab: each plugin once, sorted by name, with its source, description, skill
//! count, and the logos of the agents that have it, each agent's own word for a plugin in their
//! tooltip (P5); searched by name. An agent whose records
//! can't be read adds a line above the list, and never reads as "No plugins"; a search that
//! keeps none reads "No plugins match"; placeholder rows stand in while the first read runs.

use super::super::NativeView;
use super::super::library::LibraryTab;
use super::super::route::Route;
use super::{install_logos, plugin_tile, skills_label};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, skeleton::Skeleton, v_flex};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, px,
};
use skillbinder_design::page::GAP;
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{
    AvatarStack, Button, CardList, EmptyState, IconSize, ListRow, Notice, NoticeSize, SearchField,
    Status, Text, icon, tooltip,
};
use skillbinder_proto::{AppError, Plugin, PluginAgent, PluginsSnapshot};

/// How many placeholder rows stand in for plugins while the first read runs.
const PLACEHOLDERS: usize = 3;

/// Why the tab lists no plugin once a read has landed.
#[derive(Debug, PartialEq, Eq)]
enum Nothing {
    /// The search keeps none of the plugins.
    NoMatch,
    /// Your plugin agents have none installed.
    NoPlugins,
    /// An agent's records can't be read, so it may have some.
    Unread,
}

fn nothing_shown(plugins: &PluginsSnapshot) -> Nothing {
    if !plugins.plugins.is_empty() {
        Nothing::NoMatch
    } else if plugins.errors.is_empty() {
        Nothing::NoPlugins
    } else {
        Nothing::Unread
    }
}

/// The plugins whose name holds `query`, ignoring case; an empty query keeps every one.
pub(in super::super) fn matching<'a>(plugins: &'a PluginsSnapshot, query: &str) -> Vec<&'a Plugin> {
    let query = query.trim().to_lowercase();
    plugins
        .plugins
        .iter()
        .filter(|plugin| query.is_empty() || plugin.name.to_lowercase().contains(&query))
        .collect()
}

impl NativeView {
    /// Library's Plugins tab, with the puzzle glyph and the number of plugins; it shows with no
    /// plugin agent chosen too.
    pub(in super::super) fn plugins_tab(&self, cx: &mut Context<Self>) -> Button {
        let count = self.snapshot.plugins.plugins.len();
        self.tab_button(LibraryTab::Plugins, "Plugins", cx)
            .icon(icon("puzzle"))
            .child(Text::labeled_count("library-plugins-count", count))
    }

    pub(in super::super) fn render_plugins_tab(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let plugins = &self.snapshot.plugins;
        let query = self.plugin_search.read(cx).value().to_string();
        let search = SearchField::new("plugins-search", &self.plugin_search)
            .accessibility_label("Search plugins");
        let shown = matching(plugins, &query);
        let list = if plugins.reading {
            Some(
                CardList::new("plugins-list")
                    .rows((0..PLACEHOLDERS).map(placeholder_row))
                    .into_any_element(),
            )
        } else if !shown.is_empty() {
            Some(
                CardList::new("plugins-list")
                    .rows(shown.into_iter().map(|plugin| self.plugin_row(plugin, cx)))
                    .into_any_element(),
            )
        } else {
            match nothing_shown(plugins) {
                Nothing::NoMatch => Some(
                    EmptyState::new("plugins-no-match", "No plugins match")
                        .icon("search")
                        .into_any_element(),
                ),
                Nothing::NoPlugins => Some(
                    EmptyState::new("plugins-empty", "No plugins")
                        .icon("puzzle")
                        .into_any_element(),
                ),
                // An agent whose records can't be read may have plugins: its line says so.
                Nothing::Unread => None,
            }
        };
        let content = v_flex()
            .id("plugins-content")
            .gap(px(GAP))
            .children(
                plugins
                    .errors
                    .iter()
                    .map(|(agent, error)| read_error(*agent, error)),
            )
            .children(list);
        self.toolbar_page(
            [search.into_any_element()],
            content,
            "plugins-scrollbar",
            window,
            cx,
        )
    }

    /// A plugin's row, which opens its page.
    fn plugin_row(&self, plugin: &Plugin, cx: &mut Context<Self>) -> ListRow {
        let open = Route::Plugin(plugin.id.clone());
        let row_open = open.clone();
        let title = h_flex()
            .gap(px(space::MD))
            .min_w_0()
            .child(Text::new(plugin.name.clone()).flex_none())
            .child(
                Text::new(plugin.source.label().to_owned())
                    .muted()
                    .min_w_0()
                    .truncate(),
            );
        let trailing = h_flex()
            .id(format!("plugin-{}-agents", plugin.id))
            .gap(px(space::MD))
            .text_color(cx.theme().muted_foreground)
            .cursor_pointer()
            .tooltip(tooltip(installed_in(plugin)))
            .child(Text::new(skills_label(plugin.skills.len())).level(text::BODY_SM))
            .child(AvatarStack::new(install_logos(plugin)).ring(cx.theme().background))
            .child(icon("chevron-right").with_size(IconSize::Sm))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.navigate(open.clone(), window, cx);
            }));
        ListRow::new(format!("plugin-{}", plugin.id))
            .leading(plugin_tile(IconSize::Md, space::CONTROL_MD, cx))
            .title(title)
            .subtitle(plugin.description.clone())
            .trailing(trailing)
            .hover(true)
            .cursor_pointer()
            .on_click(cx.listener(move |view, _, window, cx| {
                view.navigate(row_open.clone(), window, cx);
            }))
    }
}

/// "Installed in Claude Code as a plugin", a line per agent that has `plugin`, each in the
/// agent's own word (P5).
fn installed_in(plugin: &Plugin) -> String {
    plugin
        .installs
        .iter()
        .map(|install| {
            let (agent, word) = (install.agent, install.agent.word());
            let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "an"
            } else {
                "a"
            };
            format!("Installed in {} as {article} {word}", agent.name())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A row standing in for a plugin while the first read runs.
fn placeholder_row(index: usize) -> ListRow {
    let line = || Skeleton::new().h(px(space::LG));
    ListRow::new(format!("plugins-placeholder-{index}"))
        .leading(Skeleton::new().size(px(space::CONTROL_MD)))
        .title(line().w_1_3())
        .subtitle(line().w_2_3())
}

/// "Couldn't read Claude Code's plugins", its reason in a tooltip; the cause is in the log. It
/// shows above the Plugins tab's list and All skills'.
pub(in super::super) fn read_error(agent: PluginAgent, error: &AppError) -> AnyElement {
    let message = format!("Couldn't read {}'s plugins", agent.name());
    h_flex()
        .id(format!("plugins-error-{}", agent.id()))
        .tooltip(tooltip(error.message.clone()))
        .child(
            Notice::new(format!("plugins-error-{}-text", agent.id()), message)
                .status(Status::Danger)
                .size(NoticeSize::Md),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Nothing, installed_in, matching, nothing_shown};
    use skillbinder_proto::{
        AppError, Plugin, PluginAgent, PluginId, PluginInstall, PluginSource, PluginsSnapshot,
    };

    #[test]
    fn search_matches_plugin_names_ignoring_case() {
        let plugin = |name: &str| Plugin {
            id: PluginId(name.to_owned()),
            name: name.to_owned(),
            description: "Ships fstack-like skills".to_owned(),
            source: PluginSource::Local,
            skills: Vec::new(),
            installs: Vec::new(),
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: Vec::new(),
        };
        let snapshot = PluginsSnapshot {
            plugins: vec![plugin("caveman"), plugin("fstack")],
            errors: Vec::new(),
            reading: false,
        };
        let names = |query: &str| -> Vec<String> {
            matching(&snapshot, query)
                .into_iter()
                .map(|plugin| plugin.name.clone())
                .collect()
        };
        assert_eq!(names(""), ["caveman", "fstack"]);
        assert_eq!(names(" FST "), ["fstack"]);
        assert_eq!(names("skills"), Vec::<String>::new());
    }

    #[test]
    fn an_empty_tab_says_why() {
        let mut snapshot = PluginsSnapshot {
            reading: false,
            ..PluginsSnapshot::default()
        };
        assert_eq!(nothing_shown(&snapshot), Nothing::NoPlugins);
        snapshot
            .errors
            .push((PluginAgent::ClaudeCode, AppError::storage()));
        assert_eq!(nothing_shown(&snapshot), Nothing::Unread);
        snapshot.plugins.push(Plugin {
            id: PluginId("fstack".to_owned()),
            name: "fstack".to_owned(),
            description: String::new(),
            source: PluginSource::Local,
            skills: Vec::new(),
            installs: Vec::new(),
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: Vec::new(),
        });
        assert_eq!(nothing_shown(&snapshot), Nothing::NoMatch);
    }

    #[test]
    fn the_agents_tooltip_names_each_agents_own_word() {
        let install = |agent| PluginInstall {
            agent,
            version: None,
            off: false,
        };
        let plugin = Plugin {
            id: PluginId("fstack".to_owned()),
            name: "fstack".to_owned(),
            description: String::new(),
            source: PluginSource::Local,
            skills: Vec::new(),
            installs: vec![
                install(PluginAgent::ClaudeCode),
                install(PluginAgent::Pi),
                install(PluginAgent::GeminiCli),
            ],
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: Vec::new(),
        };
        assert_eq!(
            installed_in(&plugin),
            "Installed in Claude Code as a plugin\nInstalled in Pi as a package\n\
             Installed in Gemini CLI as an extension"
        );
    }
}
