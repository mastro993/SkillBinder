//! GitHub Copilot's row, confirmed against Copilot CLI 1.0.118's `--help` and real installs. Its
//! folder is `COPILOT_HOME`, else `~/.copilot`. `installedPlugins` in `config.json`, which opens
//! with `//` comment lines, records each install: name, marketplace (empty for one installed
//! straight from a repository), version, `enabled`, `cache_path`, and `installed_source`, the
//! repository it was fetched from. `settings.json` holds `extraKnownMarketplaces` and
//! `enabledPlugins`; `awesome-copilot` is known without being added. `copilot plugin
//! install|update|uninstall` take the record's `name@marketplace`, and `copilot plugin
//! marketplace add` a marketplace's repository. The formats are undocumented; the tests pin the
//! shapes seen.

use super::{Installed, Records, json, listing, merge::location_key};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::*;
use std::{collections::BTreeMap, path::PathBuf};

/// The marketplace Copilot knows from the start, and its repository.
const BUILT_IN: (&str, &str) = ("awesome-copilot", "github/awesome-copilot");

#[derive(Deserialize)]
struct Config {
    #[serde(rename = "installedPlugins", default)]
    installed_plugins: Vec<Record>,
}

#[derive(Deserialize)]
struct Record {
    name: String,
    #[serde(default)]
    marketplace: String,
    version: Option<String>,
    enabled: Option<bool>,
    cache_path: PathBuf,
    installed_source: Option<Value>,
}

#[derive(Deserialize, Default)]
struct Settings {
    #[serde(rename = "enabledPlugins", default)]
    enabled_plugins: BTreeMap<String, Value>,
    #[serde(rename = "extraKnownMarketplaces", default)]
    marketplaces: BTreeMap<String, Known>,
}

#[derive(Deserialize)]
struct Known {
    source: Value,
}

/// `copilot plugin install|update|uninstall <key>`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Update => "update",
        PluginAction::Uninstall => "uninstall",
    };
    Some(["plugin", verb, key].map(str::to_owned).into())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let home = places
        .variable("COPILOT_HOME")
        .unwrap_or_else(|| places.home.join(".copilot"));
    let settings: Settings = json::read_commented(&home.join("settings.json"))?.unwrap_or_default();
    let mut marketplaces: BTreeMap<String, Option<String>> = settings
        .marketplaces
        .iter()
        .map(|(name, known)| (name.clone(), listing::repository(&known.source)))
        .collect();
    marketplaces
        .entry(BUILT_IN.0.to_owned())
        .or_insert_with(|| Some(BUILT_IN.1.to_owned()));
    let config: Option<Config> = json::read_commented(&home.join("config.json"))?;
    let installed = config
        .map(|config| config.installed_plugins)
        .unwrap_or_default()
        .into_iter()
        .map(|record| {
            let fetched = record
                .installed_source
                .as_ref()
                .and_then(|source| listing::location(source, None));
            let (key, source) = if record.marketplace.is_empty() {
                let source = fetched.map_or(PluginSource::Local, PluginSource::Git);
                (record.name.clone(), source)
            } else {
                let repository = marketplaces.get(&record.marketplace).cloned().flatten();
                let source = PluginSource::Marketplace {
                    plugin: own_location(fetched, repository.as_deref()),
                    name: record.marketplace.clone(),
                    repository,
                };
                (format!("{}@{}", record.name, record.marketplace), source)
            };
            let off = settings.enabled_plugins.get(&key) == Some(&Value::Bool(false))
                || record.enabled == Some(false);
            Installed {
                name: record.name,
                key,
                source,
                install: PluginInstall {
                    agent: PluginAgent::GitHubCopilot,
                    version: record.version,
                    off,
                },
                root: record.cache_path,
                listed_description: None,
            }
        })
        .collect();
    Ok(Records {
        installed,
        marketplaces,
    })
}

/// The plugin's own location, when Copilot fetched it from another repository than its
/// marketplace's. From the marketplace's own repository it may be the root or a folder, which
/// Copilot doesn't record, so the location is unknown and the plugin matches by marketplace;
/// so it is when the marketplace's repository is unknown.
fn own_location(
    fetched: Option<PluginLocation>,
    marketplace: Option<&str>,
) -> Option<PluginLocation> {
    let (fetched, marketplace) = (fetched?, marketplace?);
    let marketplace = PluginLocation {
        repository: marketplace.to_owned(),
        path: None,
        git_ref: None,
    };
    (location_key(&marketplace) != location_key(&fetched)).then_some(fetched)
}
