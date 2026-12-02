//! Qoder's row, confirmed against Qoder CLI 1.1.104's `--help` and real installs, which need no
//! sign-in, and the source of `@qoder-ai/qodercli` 1.1.103, its published bundle (Qoder's CLI is
//! closed source). Its folder is `QODER_CONFIG_DIR`, else `.qoder` in `QODER_CLI_HOME` or the home
//! folder; its plugins folder is `QODER_PLUGIN_CACHE_DIR`, a leading `~` meaning home, else the
//! folder's `plugins`. The records are Claude Code's format:
//! `installed_plugins_v2.json` keyed `<p>@<m>` with each install's scope, `known_marketplaces.json`,
//! clones in `marketplaces/<m>/`, and Off as `false` in `enabledPlugins` of the folder's
//! `settings.json`. It takes Claude Code's manifests after its own `.qoder-plugin/`. The program is
//! `qodercli`: `qoder` hands a first argument naming an existing path to the Qoder IDE.
//! `qodercli plugin` (an alias of `plugins`) `install|update|uninstall <p>@<m> --scope user`, and
//! `marketplace add <repository>`, run without prompts.

use super::{Records, claude};
use crate::{logging::Logger, places::Places};
use skillbinder_proto::*;

/// `qodercli plugin install|update|uninstall <key> --scope user`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Update => "update",
        PluginAction::Uninstall => "uninstall",
    };
    Some(
        ["plugin", verb, key, "--scope", "user"]
            .map(str::to_owned)
            .into(),
    )
}

pub(super) fn read(places: &Places, log: &Logger) -> AppResult<Records> {
    let config = places.variable("QODER_CONFIG_DIR").unwrap_or_else(|| {
        places
            .variable("QODER_CLI_HOME")
            .unwrap_or_else(|| places.home.clone())
            .join(".qoder")
    });
    let plugins = places
        .home_variable("QODER_PLUGIN_CACHE_DIR")
        .unwrap_or_else(|| config.join("plugins"));
    let records = plugins.join("installed_plugins_v2.json");
    claude::read_records(&records, &config, &plugins, PluginAgent::Qoder, log)
}
