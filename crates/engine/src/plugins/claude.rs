//! Claude Code's row: its user-scope installs from `installed_plugins.json` (version 2), each
//! marketplace's repository from `known_marketplaces.json`, where each plugin lives from its
//! marketplace's `marketplace.json`, and Off from `enabledPlugins` in `settings.json`; Update and
//! Uninstall run `claude plugin` on the record's key. The formats
//! are undocumented; the tests pin the shapes seen on a real install (Claude Code 2.1).

mod marketplace;

use super::{Installed, json};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::*;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize)]
struct Records {
    version: u32,
    plugins: BTreeMap<String, Vec<Record>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    scope: String,
    install_path: PathBuf,
    version: Option<String>,
}

#[derive(Deserialize)]
struct Settings {
    #[serde(rename = "enabledPlugins", default)]
    enabled_plugins: BTreeMap<String, Value>,
}

/// Claude Code's configuration folder: `CLAUDE_CONFIG_DIR`, else `~/.claude`.
fn config_dir(places: &Places) -> PathBuf {
    places
        .variable("CLAUDE_CONFIG_DIR")
        .unwrap_or_else(|| places.home.join(".claude"))
}

/// Its plugins folder: `CLAUDE_CODE_PLUGIN_CACHE_DIR`, a leading `~` meaning home, else the
/// configuration folder's `plugins`.
fn plugins_dir(places: &Places) -> PathBuf {
    match places.get("CLAUDE_CODE_PLUGIN_CACHE_DIR") {
        Some(dir) => match dir.strip_prefix("~/") {
            Some(rest) => places.home.join(rest),
            None if dir == "~" => places.home.clone(),
            None => PathBuf::from(dir),
        },
        None => config_dir(places).join("plugins"),
    }
}

/// `claude plugin update|uninstall <key> --scope user`, as Claude Code 2.1's `--help` gives them.
pub(super) fn arguments(action: PluginAction, key: &str) -> Vec<String> {
    let verb = match action {
        PluginAction::Update => "update",
        PluginAction::Uninstall => "uninstall",
    };
    ["plugin", verb, key, "--scope", "user"]
        .map(str::to_owned)
        .into()
}

pub(super) fn read(places: &Places, log: &Logger) -> AppResult<Vec<Installed>> {
    let plugins = plugins_dir(places);
    let Some(records) = json::read::<Records>(&plugins.join("installed_plugins.json"))? else {
        return Ok(Vec::new());
    };
    if records.version != 2 {
        return Err(json::unreadable().because(format_args!(
            "installed_plugins.json is version {}, not 2",
            records.version
        )));
    }
    let mut marketplaces = marketplace::Marketplaces::read(&plugins, log)?;
    let settings: Option<Settings> = json::read(&config_dir(places).join("settings.json"))?;
    let enabled = settings.map(|s| s.enabled_plugins).unwrap_or_default();
    let mut installed = Vec::new();
    for (key, records) in records.plugins {
        // A key without a marketplace is a plugin with no source.
        let (name, market) = key
            .rsplit_once('@')
            .map_or((key.as_str(), None), |(name, market)| (name, Some(market)));
        // Project and local scopes belong to one project, never listed (P4).
        for record in records.into_iter().filter(|record| record.scope == "user") {
            let (source, listed_description) = match market {
                Some(market) => marketplaces.source(name, market),
                None => (PluginSource::Local, None),
            };
            installed.push(Installed {
                name: name.to_owned(),
                key: key.clone(),
                source,
                install: PluginInstall {
                    agent: PluginAgent::ClaudeCode,
                    version: record.version,
                    off: enabled.get(&key) == Some(&Value::Bool(false)),
                },
                root: record.install_path,
                listed_description,
            });
        }
    }
    Ok(installed)
}
