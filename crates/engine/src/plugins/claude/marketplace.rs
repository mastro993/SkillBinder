//! Claude Code's marketplaces: each one's repository from `known_marketplaces.json`, and where each
//! of its plugins lives from its clone's `.claude-plugin/marketplace.json` (design T4). An entry
//! gives the plugin's location as a folder of the marketplace's repository (`./plugins/x`),
//! another repository's root (`url`, `github`), or a folder of another repository
//! (`git-subdir`). A shape not listed here leaves the location unknown. A marketplace's listing is
//! its maintainer's file, not Claude Code's record of what is installed, so one that can't be read
//! is logged and leaves its plugins' locations unknown: every installed plugin still lists.

use super::json;
use crate::logging::{Area, Level, Logger};
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::*;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Known {
    source: Value,
    install_location: Option<PathBuf>,
}

#[derive(Deserialize)]
struct Listing {
    #[serde(default)]
    plugins: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    description: Option<String>,
    source: Option<Value>,
}

/// The marketplaces Claude Code knows, each listing read once.
pub(super) struct Marketplaces<'a> {
    log: &'a Logger,
    plugins: PathBuf,
    known: BTreeMap<String, Known>,
    listings: BTreeMap<String, Vec<Entry>>,
}

impl<'a> Marketplaces<'a> {
    pub(super) fn read(plugins: &Path, log: &'a Logger) -> AppResult<Self> {
        Ok(Self {
            log,
            plugins: plugins.to_owned(),
            known: json::read(&plugins.join("known_marketplaces.json"))?.unwrap_or_default(),
            listings: BTreeMap::new(),
        })
    }

    /// Where plugin `name` from marketplace `market` comes from, and its listed description.
    pub(super) fn source(&mut self, name: &str, market: &str) -> (PluginSource, Option<String>) {
        let repository = self
            .known
            .get(market)
            .and_then(|known| marketplace_repository(&known.source));
        let entry = self.listing(market).iter().find(|entry| entry.name == name);
        let plugin = entry
            .and_then(|entry| entry.source.as_ref())
            .and_then(|source| location(source, repository.as_deref()));
        let description = entry.and_then(|entry| entry.description.clone());
        let source = PluginSource::Marketplace {
            name: market.to_owned(),
            repository,
            plugin,
        };
        (source, description)
    }

    fn listing(&mut self, market: &str) -> &[Entry] {
        if !self.listings.contains_key(market) {
            let clone = self
                .known
                .get(market)
                .and_then(|known| known.install_location.clone())
                .unwrap_or_else(|| self.plugins.join("marketplaces").join(market));
            let file = clone.join(".claude-plugin/marketplace.json");
            let entries = match json::read::<Listing>(&file) {
                Ok(listing) => listing.map(|listing| listing.plugins).unwrap_or_default(),
                Err(error) => {
                    self.log
                        .event(Level::Warn, Area::Plugins, "marketplace unreadable")
                        .field("agent", PluginAgent::ClaudeCode.id())
                        .error(&error);
                    Vec::new()
                }
            };
            self.listings.insert(market.to_owned(), entries);
        }
        self.listings.get(market).map_or(&[], Vec::as_slice)
    }
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// A marketplace's repository: GitHub's `owner/repo`, or a Git URL; a folder has none.
fn marketplace_repository(source: &Value) -> Option<String> {
    match text(source, "source")? {
        "github" => text(source, "repo"),
        "git" | "url" => text(source, "url"),
        _ => None,
    }
    .map(str::to_owned)
}

/// Where an entry's plugin lives, `repository` being its marketplace's.
fn location(source: &Value, repository: Option<&str>) -> Option<PluginLocation> {
    if let Some(folder) = source.as_str() {
        return Some(PluginLocation {
            repository: repository?.to_owned(),
            path: folder_path(folder),
            git_ref: None,
        });
    }
    let (repository, path) = match text(source, "source")? {
        "github" => (text(source, "repo")?, None),
        "url" | "git" => (text(source, "url")?, None),
        "git-subdir" => (
            text(source, "url")?,
            text(source, "path").and_then(folder_path),
        ),
        _ => return None,
    };
    Some(PluginLocation {
        repository: repository.to_owned(),
        path,
        git_ref: text(source, "ref").map(str::to_owned),
    })
}

/// A folder as an entry writes it, `./plugins/x/`, as `plugins/x`; the root is `None`.
fn folder_path(folder: &str) -> Option<String> {
    let parts: Vec<&str> = folder
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}
