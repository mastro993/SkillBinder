//! CodeBuddy's row, confirmed against CodeBuddy Code 2.188.1's `--help` and real installs in a
//! throwaway home: `marketplace add anthropics/claude-plugins-official`, then `install`, `update`,
//! and `uninstall` of `frontend-design@claude-plugins-official --scope user`. Its folder is
//! `CODEBUDDY_CONFIG_DIR`, else `~/.codebuddy`, and it records plugins as Claude Code does:
//! `plugins/installed_plugins.json` (version 2) and `plugins/known_marketplaces.json`, with Off
//! from `enabledPlugins` in `settings.json`; its built-in `codebuddy-plugins-official` comes from a
//! zip, so no repository is recorded for it. `codebuddy plugin install|update|uninstall <p>@<m>
//! --scope user` and `codebuddy plugin marketplace add <repository>` ask nothing, and exit 0 even
//! when they fail, saying why on their error output, so each command reads the records back.

use super::{Records, claude};
use crate::{logging::Logger, places::Places};
use skillbinder_proto::*;

/// `codebuddy plugin install|update|uninstall <key> --scope user`.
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
    let home = places
        .variable("CODEBUDDY_CONFIG_DIR")
        .unwrap_or_else(|| places.home.join(".codebuddy"));
    let plugins = home.join("plugins");
    let records = plugins.join("installed_plugins.json");
    claude::read_records(&records, &home, &plugins, PluginAgent::CodeBuddy, log)
}
