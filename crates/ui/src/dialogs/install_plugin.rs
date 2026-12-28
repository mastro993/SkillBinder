//! P11's "Install fstack in GitHub Copilot?" (P6, A2): the engine plans the install, and the
//! dialog names the source and what the plugin adds, the marketplace the agent adds first when it
//! lacks it, and each command; only its Install runs them, and Cancel runs nothing.

use super::{DialogState, close, footer};
use crate::copied;
use crate::pages::plugins::{change, skills_label};
use crate::state::{Route, State};
use rune::{El, col, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{PluginAction, PluginAgent, PluginChange, PluginId, PluginInstallPlan};

/// An Install waiting on the user's consent: the plugin, the agent, and what installing does.
pub(crate) struct Pending {
    plugin: PluginId,
    name: String,
    agent: PluginAgent,
    plan: PluginInstallPlan,
}

impl Pending {
    pub(crate) fn new(
        plugin: PluginId,
        name: String,
        agent: PluginAgent,
        plan: PluginInstallPlan,
    ) -> Self {
        Self {
            plugin,
            name,
            agent,
            plan,
        }
    }
}

/// Asks before running `pending`'s plan, while the window still shows its plugin's page and no
/// other dialog: a plan that lands after the user moved on asks nothing.
pub(crate) fn ask(s: &mut State, pending: Pending) {
    let Some(window) = &mut s.window else {
        return;
    };
    let on_page = window.nav.route() == &Route::Plugin(pending.plugin.clone());
    if on_page && matches!(window.dialog, DialogState::None) {
        window.dialog = DialogState::InstallPlugin(Box::new(pending));
    }
}

pub(super) fn view(s: &State, pending: &Pending, k: &Kit, layer: &mut Vec<El>) {
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .on_press(close)
        .build(k)
        .key("install-plugin-cancel");
    let install = Button::new("Install")
        .variant(ButtonVariant::Submit)
        .on_press(confirm)
        .build(k)
        .key("install-plugin-confirm");
    let plan = &pending.plan;
    let marketplace = plan.marketplace.as_ref();
    let marketplace =
        marketplace.map(|step| format!("Adds marketplace {} ({})", step.name, step.repository));
    let lines = std::iter::once(summary(plan))
        .chain(marketplace)
        .enumerate();
    let lines = lines.map(|(index, line)| {
        let line = text(line).key(format!("install-plugin-line-{index}"));
        line.font(style::BODY_SM).color(k.c.text_muted).wrap()
    });
    let commands = plan.commands.iter().enumerate().map(|(index, command)| {
        let key = format!("install-plugin-command-{index}");
        copied::command(s, &key, command, |_| {}, k)
    });
    let body = col()
        .gap(space::SM)
        .children(lines)
        .child(col().gap(space::XS).children(commands));
    let title = format!("Install {} in {}?", pending.name, pending.agent.name());
    Dialog::new("install-plugin", title)
        .open(true)
        .fit()
        .body_padded(true)
        .on_close(close)
        .child(body)
        .footer(footer(cancel, install))
        .build(k, layer);
}

/// Install: the dialog closes and the plan runs, as the user saw it.
fn confirm(s: &mut State) {
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::InstallPlugin(pending) = std::mem::take(&mut window.dialog) else {
        return;
    };
    let Pending {
        plugin,
        agent,
        plan,
        ..
    } = *pending;
    let install = PluginChange {
        plugin,
        agent,
        action: PluginAction::Install,
        confirmed: Some(plan),
    };
    change(s, install);
}

/// "From fedemas · 10 skills · 2 hooks · 1 MCP server": the source and what the plugin adds,
/// leaving out the kinds it adds none of but skills.
fn summary(plan: &PluginInstallPlan) -> String {
    let count = |count: usize, one: &str, many: &str| {
        let unit = if count == 1 { one } else { many };
        (count > 0).then(|| format!("{count} {unit}"))
    };
    let parts = [
        Some(format!("From {}", plan.source)),
        Some(skills_label(plan.skills)),
        count(plan.hooks, "hook", "hooks"),
        count(plan.mcp_servers, "MCP server", "MCP servers"),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

#[cfg(test)]
mod tests {
    use super::summary;
    use skillbinder_proto::PluginInstallPlan;

    fn plan(skills: usize, hooks: usize, mcp_servers: usize) -> PluginInstallPlan {
        PluginInstallPlan {
            source: "fedemas".into(),
            skills,
            hooks,
            mcp_servers,
            marketplace: None,
            commands: Vec::new(),
        }
    }

    #[test]
    fn the_summary_names_the_source_and_what_the_plugin_adds() {
        assert_eq!(summary(&plan(10, 0, 0)), "From fedemas · 10 skills");
        assert_eq!(
            summary(&plan(10, 2, 1)),
            "From fedemas · 10 skills · 2 hooks · 1 MCP server"
        );
        assert_eq!(
            summary(&plan(1, 1, 3)),
            "From fedemas · 1 skill · 1 hook · 3 MCP servers"
        );
    }
}
