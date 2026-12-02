//! Codex's row, confirmed against Codex 0.172.0's `--help` and real installs. Its folder is
//! `CODEX_HOME`, else `~/.codex`. `config.toml` records each install as `[plugins."<p>@<m>"]`,
//! `enabled = false` when Off, and each added marketplace as `[marketplaces.<m>]` with its Git
//! `source`; an install's files are in `plugins/cache/<m>/<p>/<version>/`, and a marketplace's
//! clone, whose listing says where each plugin lives, in `.tmp/marketplaces/<m>/`. `codex plugin
//! add|remove` take `<p>@<m>`, and `codex plugin marketplace add` a marketplace's repository.
//! Codex has no per-plugin update: `codex plugin marketplace upgrade` refreshes a whole
//! marketplace, so a behind install gets no Update (A8).

use super::{Installed, Records, json, listing};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Default)]
struct Config {
    #[serde(default)]
    plugins: BTreeMap<String, Entry>,
    #[serde(default)]
    marketplaces: BTreeMap<String, Marketplace>,
}

#[derive(Deserialize)]
struct Entry {
    enabled: Option<bool>,
}

#[derive(Deserialize)]
struct Marketplace {
    source_type: Option<String>,
    source: Option<String>,
}

impl Marketplace {
    /// Its Git repository; a local folder has none.
    fn repository(&self) -> Option<String> {
        (self.source_type.as_deref() != Some("local"))
            .then(|| self.source.clone())
            .flatten()
    }
}

/// `codex plugin add|remove <key>`; no Update.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "add",
        PluginAction::Uninstall => "remove",
        PluginAction::Update => return None,
    };
    Some(["plugin", verb, key].map(str::to_owned).into())
}

pub(super) fn read(places: &Places, log: &Logger) -> AppResult<Records> {
    let home = places
        .variable("CODEX_HOME")
        .unwrap_or_else(|| places.home.join(".codex"));
    let path = home.join("config.toml");
    let config: Config = match json::bytes(&path)? {
        Some(bytes) => toml::from_str(&String::from_utf8_lossy(&bytes)).map_err(|error| {
            json::unreadable().because(format_args!("parsing {}: {error}", path.display()))
        })?,
        None => Config::default(),
    };
    let mut listings = BTreeMap::new();
    let mut installed = Vec::new();
    for (key, entry) in &config.plugins {
        let Some((name, market)) = key.rsplit_once('@') else {
            continue;
        };
        let repository = config
            .marketplaces
            .get(market)
            .and_then(Marketplace::repository);
        let entries = listings.entry(market).or_insert_with(|| {
            let clone = home.join(".tmp/marketplaces").join(market);
            listing::read(&clone, PluginAgent::Codex, log)
        });
        let listed = entries.iter().find(|entry| entry.name == name);
        let (root, version) = newest(&home.join("plugins/cache").join(market).join(name));
        installed.push(Installed {
            name: name.to_owned(),
            key: key.clone(),
            source: PluginSource::Marketplace {
                name: market.to_owned(),
                plugin: listed.and_then(|entry| entry.location(repository.as_deref())),
                repository,
            },
            install: PluginInstall {
                agent: PluginAgent::Codex,
                version,
                off: entry.enabled == Some(false),
            },
            root,
            listed_description: listed.and_then(|entry| entry.description.clone()),
        });
    }
    Ok(Records {
        installed,
        marketplaces: config
            .marketplaces
            .iter()
            .map(|(name, market)| (name.clone(), market.repository()))
            .collect(),
    })
}

/// The install's folder in `plugin`, one per version, and that version: the highest release when
/// there are several, so `0.10.0` beats `0.9.0`, then the last by name. With none, `plugin`
/// itself and no version.
fn newest(plugin: &Path) -> (PathBuf, Option<String>) {
    let mut versions: Vec<PathBuf> = fs::read_dir(plugin)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    versions.sort_by_key(|folder| {
        let name = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        (name.as_deref().and_then(release), name)
    });
    match versions.pop() {
        Some(folder) => {
            let version = folder
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            (folder, version)
        }
        None => (plugin.to_owned(), None),
    }
}

/// A folder name's release numbers, `v` allowed, such as `0.10.0`; `None` for a commit id.
fn release(name: &str) -> Option<Vec<u64>> {
    let core = name.strip_prefix('v').unwrap_or(name);
    core.split('.').map(|part| part.parse().ok()).collect()
}
