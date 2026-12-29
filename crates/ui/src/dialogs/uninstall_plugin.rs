//! A1's "Uninstall fstack from Claude Code?", with Uninstall as a danger button and Cancel; there
//! is no Undo. Update runs without asking.

use super::{DialogState, close, footer};
use crate::pages::plugins::{change, plugin};
use crate::state::State;
use rune::El;
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::dialog::CONFIRM_WIDTH;
use skillbinder_proto::{PluginAction, PluginAgent, PluginChange, PluginId};

pub(crate) struct UninstallPlugin {
    plugin: PluginId,
    agent: PluginAgent,
    /// The Uninstall button that asked, which takes the focus back once the dialog closes.
    opener: String,
}

/// Asks before uninstalling `plugin` from `agent`, for the button keyed `opener`.
pub(crate) fn ask(s: &mut State, plugin: PluginId, agent: PluginAgent, opener: String) {
    if let Some(window) = &mut s.window {
        let dialog = UninstallPlugin {
            plugin,
            agent,
            opener,
        };
        window.dialog = DialogState::UninstallPlugin(dialog);
    }
}

pub(super) fn view(s: &State, dialog: &UninstallPlugin, k: &Kit, layer: &mut Vec<El>) {
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .on_press(close)
        .build(k)
        .key("uninstall-plugin-cancel");
    let uninstall = Button::new("Uninstall")
        .variant(ButtonVariant::Danger)
        .on_press(confirm)
        .build(k)
        .key("uninstall-plugin-confirm");
    let name =
        plugin(s, &dialog.plugin).map_or_else(|| dialog.plugin.to_string(), |p| p.name.clone());
    let title = format!("Uninstall {name} from {}?", dialog.agent.name());
    Dialog::new("uninstall-plugin", title)
        .open(true)
        .fit()
        .width(CONFIRM_WIDTH)
        .body_padded(true)
        .on_close(close)
        .focus_return(dialog.opener.as_str())
        .footer(footer(cancel, uninstall))
        .build(k, layer);
}

/// Uninstall: the dialog closes and the agent's installer runs.
fn confirm(s: &mut State) {
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::UninstallPlugin(dialog) = std::mem::take(&mut window.dialog) else {
        return;
    };
    let uninstall = PluginChange {
        plugin: dialog.plugin,
        agent: dialog.agent,
        action: PluginAction::Uninstall,
        confirmed: None,
    };
    change(s, uninstall);
}
