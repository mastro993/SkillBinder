//! Kode's row, confirmed against `@shareai-lab/kode` 2.2.1's `--help`, real installs, and its
//! source (shareAI-lab/Kode-CLI at `b5fff92e`). Its folder is `KODE_CONFIG_DIR`, else
//! `CLAUDE_CONFIG_DIR`, else `~/.kode`. `installed-skill-plugins.json` there records every scope's
//! installs keyed `<p>@<m>`, each with its `scope`, `isEnabled` (Off when `false`), and, for a
//! plugin with a manifest, its `pluginRoot`, `plugins/installed/<p>/<m>/`; no version. A
//! marketplace entry without a manifest is a skill pack, whose skills are copied loose into Kode's
//! skills folder, where the scan finds them, so its listed plugin has no folder of skills.
//! `plugins/known_marketplaces.json` is Claude Code's format, with clones in
//! `plugins/marketplaces/<m>/`. `kode plugin install|uninstall <p>@<m> --scope user` and `kode
//! plugin marketplace add <repository>` run without prompts; Kode has no plugin update (A8).

use super::{Installed, Records, claude::marketplace::Marketplaces, json};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    plugin: String,
    marketplace: String,
    /// Kode reads a missing scope as `user`.
    scope: Option<String>,
    is_enabled: Option<bool>,
    plugin_root: Option<PathBuf>,
}

/// `kode plugin install|uninstall <key> --scope user`; no Update.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Uninstall => "uninstall",
        PluginAction::Update => return None,
    };
    Some(
        ["plugin", verb, key, "--scope", "user"]
            .map(str::to_owned)
            .into(),
    )
}

pub(super) fn read(places: &Places, log: &Logger) -> AppResult<Records> {
    let home = places
        .variable("KODE_CONFIG_DIR")
        .or_else(|| places.variable("CLAUDE_CONFIG_DIR"))
        .unwrap_or_else(|| places.home.join(".kode"));
    let plugins = home.join("plugins");
    let mut marketplaces = Marketplaces::read(&plugins, PluginAgent::Kode, log)?;
    let records: BTreeMap<String, Record> =
        json::read(&home.join("installed-skill-plugins.json"))?.unwrap_or_default();
    let installed = records
        .into_iter()
        .filter(|(_, record)| record.scope.as_deref().is_none_or(|scope| scope == "user"))
        .map(|(key, record)| {
            let (source, listed_description) =
                marketplaces.source(&record.plugin, &record.marketplace);
            let root = record.plugin_root.unwrap_or_else(|| {
                plugins
                    .join("installed")
                    .join(&record.plugin)
                    .join(&record.marketplace)
            });
            Installed {
                name: record.plugin,
                key,
                source,
                install: PluginInstall {
                    agent: PluginAgent::Kode,
                    version: None,
                    off: record.is_enabled == Some(false),
                },
                root,
                listed_description,
            }
        })
        .collect();
    Ok(Records {
        installed,
        marketplaces: marketplaces.known(),
    })
}
