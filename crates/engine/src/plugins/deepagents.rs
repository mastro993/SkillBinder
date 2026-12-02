//! Deep Agents' row, confirmed against the source of Deep Agents Code 0.2.16
//! (langchain-ai/deepagents at `d41de374`, `libs/code`). Its folder is `DEEPAGENTS_HOME`, a
//! leading `~` meaning home, else `~/.deepagents`; its records are in the folder's `.state/`:
//! `installed_plugins.json` (version 2) keyed `<p>@<m>`, each install's `installPath` and
//! `version`; `plugin_state.json`, whose `enabledPlugins` holds only plugins turned on, so an
//! install missing there is Off; and `plugin_marketplaces.json`, each marketplace's `source_type`,
//! `source`, and clone at `install_location`. `langchain-plugins` is known without being added,
//! unless removed, which records it as `null`. Plugins are installed per user only, and take
//! Claude Code's and Codex's manifests. `dcode plugin install|update|uninstall <p>@<m>` and `dcode
//! plugin marketplace add <repository>` never prompt.

use super::{Installed, Records, json, listing};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use skillbinder_proto::*;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// The marketplace Deep Agents knows from the start, and its repository.
const BUILT_IN: (&str, &str) = ("langchain-plugins", "langchain-ai/langchain-plugins");

#[derive(Deserialize)]
struct InstalledPlugins {
    version: u32,
    plugins: BTreeMap<String, Vec<Record>>,
}

#[derive(Deserialize)]
struct Record {
    #[serde(rename = "installPath", alias = "install_path")]
    install_path: PathBuf,
    version: Option<String>,
}

#[derive(Deserialize, Default)]
struct State {
    #[serde(rename = "enabledPlugins", default)]
    enabled_plugins: BTreeMap<String, bool>,
}

#[derive(Deserialize, Default)]
struct Known {
    #[serde(default)]
    marketplaces: BTreeMap<String, Option<Marketplace>>,
}

#[derive(Deserialize)]
struct Marketplace {
    source_type: String,
    source: String,
    install_location: Option<PathBuf>,
}

impl Marketplace {
    /// Its Git repository; a folder or file has none.
    fn repository(&self) -> Option<String> {
        matches!(self.source_type.as_str(), "github" | "git" | "url").then(|| self.source.clone())
    }
}

/// `dcode plugin install|update|uninstall <key>`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Update => "update",
        PluginAction::Uninstall => "uninstall",
    };
    Some(["plugin", verb, key].map(str::to_owned).into())
}

pub(super) fn read(places: &Places, log: &Logger) -> AppResult<Records> {
    let home = expand(places, "DEEPAGENTS_HOME").unwrap_or_else(|| places.home.join(".deepagents"));
    let state = home.join(".state");
    let marketplaces = marketplaces(places, &state, &home)?;
    let Some(records) = json::read::<InstalledPlugins>(&state.join("installed_plugins.json"))?
    else {
        return Ok(records_of(marketplaces, Vec::new()));
    };
    if records.version != 2 {
        return Err(json::unreadable().because(format_args!(
            "installed_plugins.json is version {}, not 2",
            records.version
        )));
    }
    let enabled = json::read::<State>(&state.join("plugin_state.json"))?
        .unwrap_or_default()
        .enabled_plugins;
    let mut listings = BTreeMap::new();
    let mut installed = Vec::new();
    for (key, records) in records.plugins {
        let Some((name, market)) = key.rsplit_once('@') else {
            continue;
        };
        let Some(record) = records.into_iter().next() else {
            continue;
        };
        let known = marketplaces.get(market);
        let repository = known.and_then(Marketplace::repository);
        let entries = listings.entry(market.to_owned()).or_insert_with(|| {
            known
                .and_then(|known| known.install_location.as_deref())
                .map(|clone| listing::read(clone, PluginAgent::DeepAgents, log))
                .unwrap_or_default()
        });
        let listed = entries.iter().find(|entry| entry.name == name);
        installed.push(Installed {
            name: name.to_owned(),
            source: PluginSource::Marketplace {
                name: market.to_owned(),
                plugin: listed.and_then(|entry| entry.location(repository.as_deref())),
                repository,
            },
            install: PluginInstall {
                agent: PluginAgent::DeepAgents,
                version: record.version,
                off: enabled.get(&key) != Some(&true),
            },
            root: record.install_path,
            listed_description: listed.and_then(|entry| entry.description.clone()),
            key,
        });
    }
    Ok(records_of(marketplaces, installed))
}

fn records_of(marketplaces: BTreeMap<String, Marketplace>, installed: Vec<Installed>) -> Records {
    Records {
        installed,
        marketplaces: marketplaces
            .iter()
            .map(|(name, market)| (name.clone(), market.repository()))
            .collect(),
    }
}

/// The marketplaces Deep Agents knows: those added, and `langchain-plugins` unless added or
/// removed, its clone where Deep Agents keeps it: `DEEPAGENTS_CODE_PLUGIN_CACHE_DIR`, else
/// `home`'s `plugins`, then `marketplaces/repository-<sha256 of its source>`.
fn marketplaces(
    places: &Places,
    state: &Path,
    home: &Path,
) -> AppResult<BTreeMap<String, Marketplace>> {
    let known: Known = json::read(&state.join("plugin_marketplaces.json"))?.unwrap_or_default();
    let (name, source) = BUILT_IN;
    let listed = known.marketplaces.contains_key(name);
    let mut marketplaces: BTreeMap<String, Marketplace> = known
        .marketplaces
        .into_iter()
        .filter_map(|(name, market)| Some((name, market?)))
        .collect();
    if !listed {
        let cache = expand(places, "DEEPAGENTS_CODE_PLUGIN_CACHE_DIR")
            .unwrap_or_else(|| home.join("plugins"));
        let hash = Sha256::digest(format!("marketplace-github-{source}"));
        let built_in = Marketplace {
            source_type: "github".to_owned(),
            source: source.to_owned(),
            install_location: Some(cache.join(format!("marketplaces/repository-{hash:x}"))),
        };
        marketplaces.insert(name.to_owned(), built_in);
    }
    Ok(marketplaces)
}

/// The folder environment variable `name` names, a leading `~` meaning home.
fn expand(places: &Places, name: &str) -> Option<PathBuf> {
    let dir = places.get(name)?;
    Some(match dir.strip_prefix('~') {
        Some(rest) => places.home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(dir),
    })
}
