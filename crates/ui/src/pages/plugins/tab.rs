//! Library's Plugins tab: each plugin once, sorted by name, with its source, description, skill
//! count, and the logos of the agents that have it, each agent's own word for a plugin in their
//! tooltip (P5); searched by name. An agent whose records can't be read adds a line above the
//! list, and never reads as "No plugins"; a search that keeps none reads "No plugins match";
//! placeholder rows stand in while the first read runs.

use super::{install_logos, open, part, plugin_tile, skills_label};
use crate::pages::explore::cards::skeleton_line;
use crate::shell::Page;
use crate::state::{Route, State, WindowState};
use rune::{El, col, icon, row, text};
use rune_kit::{Kit, ListRow, Skeleton, TextInput};
use skillbinder_design::card_list::card_list;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::icons::{ARROW_RIGHT, PUZZLE, SEARCH};
use skillbinder_design::library::{SEARCH_MIN_WIDTH, TOOLBAR_HEIGHT};
use skillbinder_design::notice::danger_notice;
use skillbinder_design::page;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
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
fn matching<'a>(plugins: &'a PluginsSnapshot, query: &str) -> Vec<&'a Plugin> {
    let query = query.trim().to_lowercase();
    let named = |plugin: &&Plugin| query.is_empty() || plugin.name.to_lowercase().contains(&query);
    plugins.plugins.iter().filter(named).collect()
}

/// Library on its Plugins tab, under Library's `title` tabs and `actions`.
pub(crate) fn view(s: &State, window: &WindowState, title: El, actions: Vec<El>, k: &Kit) -> Page {
    let plugins = &s.snapshot.plugins;
    let search = &window.pages.plugins.search;
    let shown = matching(plugins, &search.text);
    let list = if plugins.reading {
        Some(card_list(
            (0..PLACEHOLDERS).map(|index| placeholder(index, k)),
            k,
        ))
    } else if !shown.is_empty() {
        Some(card_list(
            shown.into_iter().map(|plugin| plugin_row(plugin, k)),
            k,
        ))
    } else {
        match nothing_shown(plugins) {
            Nothing::NoMatch => {
                Some(EmptyState::icon("plugins-no-match", &SEARCH, "No plugins match").build(k))
            }
            Nothing::NoPlugins => {
                Some(EmptyState::icon("plugins-empty", &PUZZLE, "No plugins").build(k))
            }
            // An agent whose records can't be read may have plugins: its line says so.
            Nothing::Unread => None,
        }
    };
    let errors = plugins
        .errors
        .iter()
        .map(|(agent, error)| read_error(*agent, error, k));
    let body = col()
        .key("plugins-content")
        .w_full()
        .gap(page::GAP)
        .children(errors)
        .children(list.map(|list| list.key("plugins-list")));
    Page {
        title: Some(title),
        actions,
        toolbar: Some(toolbar(search, k)),
        body,
    }
}

/// The tab's own search field, "Search plugins".
fn toolbar(search: &rune::TextEdit, k: &Kit) -> El {
    let field = TextInput::new(search)
        .placeholder("Search plugins")
        .label("Search plugins")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(None)
        .on_edit_opt(|s: &mut State| part(s).map(|page| &mut page.search))
        .build(k)
        .key("plugins-search")
        .grow(1.0)
        .min_w(SEARCH_MIN_WIDTH);
    row()
        .key("plugins-toolbar")
        .w_full()
        .h(TOOLBAR_HEIGHT)
        .items_center()
        .child(field)
}

/// A plugin's row, which opens its page.
fn plugin_row(plugin: &Plugin, k: &Kit) -> El {
    let name = text(plugin.name.as_str())
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .key(format!("plugin-{}-name", plugin.id));
    let source = text(plugin.source.label().to_owned())
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .truncate()
        .shrink()
        .min_w(0.0);
    let title = row()
        .min_w(0.0)
        .gap(space::MD)
        .items_center()
        .child(name)
        .child(source);
    let count = text(skills_label(plugin.skills.len()))
        .key(format!("plugin-{}-skills", plugin.id))
        .font(style::BODY_SM)
        .color(k.c.text_muted);
    let agents = row()
        .key(format!("plugin-{}-agents", plugin.id))
        .gap(space::MD)
        .items_center()
        .help(installed_in(plugin))
        .child(count)
        .child(install_logos(plugin, k.c.page, k))
        .child(icon(&ARROW_RIGHT, glyph::SM).color(k.c.text_muted));
    ListRow::new(plugin.name.as_str())
        .key(format!("plugin-{}", plugin.id))
        .leading(plugin_tile(glyph::MD, space::CONTROL_MD, k))
        .title_with(move |_, _| title)
        .description(plugin.description.as_str())
        .trailing_accessory(agents)
        .on_press(open(Route::Plugin(plugin.id.clone())))
        .build(k)
}

/// "Installed in Claude Code as a plugin", a line per agent that has `plugin`, each in the
/// agent's own word (P5).
fn installed_in(plugin: &Plugin) -> String {
    let line = |agent: PluginAgent| {
        let word = agent.word();
        let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        format!("Installed in {} as {article} {word}", agent.name())
    };
    let lines: Vec<String> = plugin
        .installs
        .iter()
        .map(|install| line(install.agent))
        .collect();
    lines.join("\n")
}

/// A row standing in for a plugin while the first read runs.
fn placeholder(index: usize, k: &Kit) -> El {
    let tile = Skeleton::new()
        .width(space::CONTROL_MD)
        .height(space::CONTROL_MD);
    let tile = tile.color(k.c.hover).build(k);
    let lines = [(1, 3), (2, 3)].map(|share| skeleton_line(share, k));
    let lines = col().grow(1.0).gap(space::XS).children(lines);
    row()
        .key(format!("plugins-placeholder-{index}"))
        .w_full()
        .px(space::LG)
        .py(space::MD)
        .gap(space::LG)
        .items_center()
        .child(tile)
        .child(lines)
        .a11y_hidden()
}

/// "Couldn't read Claude Code's plugins", its reason in a tooltip; the cause is in the log. It
/// shows above the Plugins tab's list and All skills'.
pub(crate) fn read_error(agent: PluginAgent, error: &AppError, k: &Kit) -> El {
    let message = format!("Couldn't read {}'s plugins", agent.name());
    let key = format!("plugins-error-{}", agent.id());
    row()
        .key(key.clone())
        .help(error.message.as_str())
        .child(danger_notice(format!("{key}-text"), message, k))
}

#[cfg(test)]
mod tests;
