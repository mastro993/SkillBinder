//! A plugin page's Agents card (design T6, A1, A2, A3, P9, P11): each of your plugin agents with
//! its logo and status, Update while its install is behind, Uninstall, which asks first, or
//! Install, which plans the install and asks first naming what it runs. A command runs through the
//! agent's own installer: its button spins while it runs and that agent's other buttons wait,
//! while other agents' rows stay usable; a failure shows the installer's last error line under
//! the row. A plugin with no source to install from, or an agent whose records couldn't be read,
//! shows Install unavailable, saying why.

use super::page::section;
use super::{agent_status, chosen_agents, part, word_tip};
use crate::dialogs::{install_plugin, uninstall_plugin};
use crate::logos::agent_logo;
use crate::short_work;
use crate::state::State;
use rune::{El, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Spinner};
use skillbinder_design::card_list::card_list;
use skillbinder_design::list_row::ListRow;
use skillbinder_design::notice::danger_notice;
use skillbinder_design::section_header::section_header;
use skillbinder_design::tokens::{icon as glyph, space};
use skillbinder_proto::{Plugin, PluginAction, PluginAgent, PluginChange, PluginId};

/// Each of your plugin agents with whether it has the plugin and what it can do about it.
pub(super) fn card(s: &State, plugin: &Plugin, k: &Kit) -> El {
    let rows = chosen_agents(&s.snapshot)
        .into_iter()
        .map(|agent| agent_row(s, plugin, agent, k));
    let header = section_header("plugin-agents-header", "Agents", None, k);
    section(header, card_list(rows, k).key("plugin-agents"))
}

fn agent_row(s: &State, plugin: &Plugin, agent: PluginAgent, k: &Kit) -> El {
    let key = format!("plugin-agent-{}", agent.id());
    let rows = s.window.as_ref().map(|window| &window.pages.plugins.rows);
    let error = rows.and_then(|rows| rows.error(&plugin.id, agent));
    let error = error.map(|line| danger_notice(format!("{key}-error"), line, k));
    let logo = agent_logo(agent.id()).el(glyph::MD, k.c.text_base, false);
    let row = ListRow::new(key.clone(), agent.name())
        .leading(logo)
        .detail(agent_status(plugin, agent))
        .under(error);
    let row = match word_tip(agent) {
        Some(tip) => row.title_help(tip),
        None => row,
    };
    // A page kept after the plugin's last Uninstall offers nothing to install (A9), and an agent
    // that can't use the plugin has no Install (P9).
    let listed = s.snapshot.plugins.plugin(&plugin.id).is_some();
    let usable = !plugin.cant_use.contains(&agent);
    let row = match plugin.install(agent) {
        Some(_) => row.trailing(installed(s, plugin, agent, k)),
        None if listed && usable => row.trailing(install(s, plugin, agent, k)),
        None => row,
    };
    row.build(k)
}

/// What `agent` runs on `plugin`, and whether it runs anything.
fn running(s: &State, plugin: &PluginId, agent: PluginAgent) -> (Option<PluginAction>, bool) {
    let rows = s.window.as_ref().map(|window| &window.pages.plugins.rows);
    let running = rows.and_then(|rows| rows.running(plugin, agent));
    (running, rows.is_some_and(|rows| rows.busy(agent)))
}

/// A small row button reading `label`, named `name`, spinning while `spins`.
fn button(label: &'static str, name: String, spins: bool, k: &Kit) -> Button {
    let button = Button::new(name)
        .control_size(ControlSize::Small)
        .variant(ButtonVariant::Outline)
        .label_with(move |font, ink| rune::text(label).font(font).color(ink));
    match spins {
        true => button
            .variant(ButtonVariant::Loading)
            .leading(Spinner::new().size(glyph::SM).build(k)),
        false => button,
    }
}

/// An installed row's Update, while it is behind (P8), and Uninstall, which asks first (A1).
fn installed(s: &State, plugin: &Plugin, agent: PluginAgent, k: &Kit) -> El {
    let key = format!("plugin-agent-{}", agent.id());
    let (running, busy) = running(s, &plugin.id, agent);
    let update = plugin.behind(agent).then(|| {
        let change = PluginChange {
            plugin: plugin.id.clone(),
            agent,
            action: PluginAction::Update,
            confirmed: None,
        };
        let name = format!("Update {} in {}", plugin.name, agent.name());
        button("Update", name, running == Some(PluginAction::Update), k)
            .aria_disabled(busy)
            .on_press(move |s: &mut State| self::change(s, change.clone()))
            .build(k)
            .key(format!("{key}-update"))
    });
    let (id, opener) = (plugin.id.clone(), format!("{key}-uninstall"));
    let name = format!("Uninstall {} from {}", plugin.name, agent.name());
    let uninstall = button(
        "Uninstall",
        name,
        running == Some(PluginAction::Uninstall),
        k,
    )
    .aria_disabled(busy)
    .on_press(move |s: &mut State| uninstall_plugin::ask(s, id.clone(), agent, opener.clone()))
    .build(k)
    .key(format!("{key}-uninstall"));
    row()
        .gap(space::MD)
        .items_center()
        .children(update)
        .child(uninstall)
}

/// A Not installed row's Install, which plans the install and asks first; unavailable with "No
/// source to install from" when there is none (A2), or while the agent's records can't be read.
fn install(s: &State, plugin: &Plugin, agent: PluginAgent, k: &Kit) -> El {
    let key = format!("plugin-agent-{}-install", agent.id());
    let (running, busy) = running(s, &plugin.id, agent);
    let name = format!("Install {} in {}", plugin.name, agent.name());
    let button = button("Install", name, running == Some(PluginAction::Install), k);
    let unread = s.snapshot.plugins.errors.iter().any(|(a, _)| *a == agent);
    let blocked = if plugin.no_source.contains(&agent) {
        Some("No source to install from".to_owned())
    } else if unread {
        Some(format!("Couldn't read {}'s plugins", agent.name()))
    } else {
        None
    };
    if let Some(reason) = blocked {
        return button.aria_disabled(true).help(reason).build(k).key(key);
    }
    let (id, plugin_name) = (plugin.id.clone(), plugin.name.clone());
    button
        .aria_disabled(busy)
        .on_press(move |s: &mut State| plan(s, id.clone(), plugin_name.clone(), agent))
        .build(k)
        .key(key)
}

/// Runs `change` unless its agent runs another command, clearing its row's error first. The
/// plugins are read again after it, whether it worked or not.
pub(crate) fn change(s: &mut State, change: PluginChange) {
    let Some(page) = part(s) else {
        return;
    };
    if !page.rows.start(&change.plugin, change.agent, change.action) {
        return;
    }
    let (plugin, agent) = (change.plugin.clone(), change.agent);
    let client = s.svc.client.clone();
    let changing = async move { client.change_plugin(change).await };
    short_work::ask(s, changing, move |s, changed, _| {
        let Some(window) = &mut s.window else {
            return;
        };
        let rows = &mut window.pages.plugins.rows;
        rows.finish(agent);
        if let Err(error) = changed {
            rows.fail(window.nav.route(), plugin, agent, error);
        }
    });
}

/// Asks the engine what installing `plugin` into `agent` does, then asks the user (P11); a plan
/// that fails shows under the row, as a failed command does.
fn plan(s: &mut State, plugin: PluginId, name: String, agent: PluginAgent) {
    let Some(page) = part(s) else {
        return;
    };
    page.rows.clear_error(&plugin, agent);
    let (client, asked) = (s.svc.client.clone(), plugin.clone());
    let planning = async move { client.plan_plugin_install(asked, agent).await };
    short_work::ask(s, planning, move |s, planned, _| match planned {
        Ok(plan) => install_plugin::ask(s, install_plugin::Pending::new(plugin, name, agent, plan)),
        Err(error) => {
            if let Some(window) = &mut s.window {
                let rows = &mut window.pages.plugins.rows;
                rows.fail(window.nav.route(), plugin, agent, error);
            }
        }
    });
}
