//! Install on a plugin page's Not installed rows (P6, P11, A2). Every Install confirms first:
//! the engine plans it, and the dialog names the source, what the plugin adds, the marketplace
//! the agent adds first when it lacks it, and the commands; only its Install runs them. A plugin
//! with no source to install from, or an agent whose records couldn't be read, shows Install
//! disabled, saying why.

use super::super::{DialogState, NativeView};
use super::skills_label;
use gpui_kit::component::{dialog::Dialog, v_flex};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, px};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{Button, CodeBlock, DialogFooter, DialogHeader, DialogSize, Text};
use skillbinder_proto::{
    Plugin, PluginAction, PluginAgent, PluginChange, PluginId, PluginInstallPlan,
};

/// An Install waiting on the user's consent: the plugin, the agent, and what installing does.
pub(in crate::native_view) struct PendingInstall {
    plugin: PluginId,
    name: String,
    agent: PluginAgent,
    plan: PluginInstallPlan,
}

impl NativeView {
    /// A Not installed row's Install, which plans the install and asks first; disabled with
    /// "No source to install from" when there is none (A2), or while the agent's records can't be
    /// read. It turns while its command runs.
    pub(super) fn install_button(
        &self,
        plugin: &Plugin,
        agent: PluginAgent,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let button = Button::new(format!("plugin-agent-{}-install", agent.id()))
            .small()
            .label("Install")
            .accessibility_label(format!("Install {} in {}", plugin.name, agent.name()))
            .loading(self.plugin_rows.running(&plugin.id, agent) == Some(PluginAction::Install));
        let unread = self
            .snapshot
            .plugins
            .errors
            .iter()
            .any(|(a, _)| *a == agent);
        let blocked = if plugin.no_source.contains(&agent) {
            Some("No source to install from".to_owned())
        } else if unread {
            Some(format!("Couldn't read {}'s plugins", agent.name()))
        } else {
            None
        };
        if let Some(reason) = blocked {
            return button.inactive(true).tooltip(reason).into_any_element();
        }
        let (id, name) = (plugin.id.clone(), plugin.name.clone());
        button
            .inactive(self.plugin_rows.busy(agent))
            .on_click(cx.listener(move |view, _, _, cx| {
                view.plan_install(id.clone(), name.clone(), agent, cx);
            }))
            .into_any_element()
    }

    /// Asks the engine what installing `plugin` into `agent` does, then opens P11's dialog; a
    /// plan that fails shows under the row, as a failed command does.
    fn plan_install(
        &mut self,
        plugin: PluginId,
        name: String,
        agent: PluginAgent,
        cx: &mut Context<Self>,
    ) {
        self.plugin_rows.clear_error(&plugin, agent);
        let client = self.client.clone();
        let asked = plugin.clone();
        self.ask(
            async move { client.plan_plugin_install(asked, agent).await },
            move |view, plan, cx| {
                match plan {
                    Ok(plan) => {
                        view.dialog = DialogState::InstallPlugin(Box::new(PendingInstall {
                            plugin,
                            name,
                            agent,
                            plan,
                        }));
                    }
                    Err(error) => view.plugin_rows.fail(&view.route, plugin, agent, error),
                }
                cx.notify();
            },
            cx,
        );
    }

    /// P11's "Install fstack in GitHub Copilot?": the source and what the plugin adds, any
    /// marketplace step (P6), and each command. Cancel runs nothing.
    pub(in crate::native_view) fn install_plugin_dialog(
        &self,
        dialog: Dialog,
        pending: &PendingInstall,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let change = PluginChange {
            plugin: pending.plugin.clone(),
            agent: pending.agent,
            action: PluginAction::Install,
            confirmed: Some(pending.plan.clone()),
        };
        let install = Button::new("install-plugin-confirm")
            .label("Install")
            .primary()
            .on_click(cx.listener(move |view, _, _, cx| {
                view.dialog = DialogState::None;
                view.change_plugin(change.clone(), cx);
            }));
        let footer = DialogFooter::new()
            .secondary(self.dialog_cancel("install-plugin-cancel", cx))
            .primary(install);
        let plan = &pending.plan;
        let lines = std::iter::once(summary(plan))
            .chain(
                plan.marketplace
                    .as_ref()
                    .map(|step| format!("Adds marketplace {} ({})", step.name, step.repository)),
            )
            .enumerate()
            .map(|(index, line)| {
                Text::labeled(("install-plugin-line", index), line)
                    .level(text::BODY_SM)
                    .muted()
            });
        let commands = plan.commands.iter().enumerate().map(|(index, command)| {
            CodeBlock::new(("install-plugin-command", index), command.clone())
        });
        let title = format!("Install {} in {}?", pending.name, pending.agent.name());
        self.dialog_frame(DialogSize::Standard, DialogHeader::new(title), cx)
            .footer(footer)
            .apply(dialog, cx)
            .child(
                v_flex()
                    .gap(px(space::SM))
                    .children(lines)
                    .child(v_flex().gap(px(space::XS)).children(commands)),
            )
    }
}

/// "From fedemas · 10 skills · 2 hooks · 1 MCP server": the source and what the plugin adds,
/// leaving out the kinds it adds none of but skills.
fn summary(plan: &PluginInstallPlan) -> String {
    let count = |count: usize, one: &str, many: &str| {
        format!("{count} {}", if count == 1 { one } else { many })
    };
    let mut parts = vec![format!("From {}", plan.source), skills_label(plan.skills)];
    if plan.hooks > 0 {
        parts.push(count(plan.hooks, "hook", "hooks"));
    }
    if plan.mcp_servers > 0 {
        parts.push(count(plan.mcp_servers, "MCP server", "MCP servers"));
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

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
