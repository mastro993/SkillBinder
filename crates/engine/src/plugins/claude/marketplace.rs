//! Claude Code's marketplaces: each one's repository from `known_marketplaces.json`, and where each
//! of its plugins lives from its clone's listing (design T4).

use super::super::{json, listing};
use crate::logging::Logger;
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

/// The marketplaces Claude Code knows, each listing read once.
pub(super) struct Marketplaces<'a> {
    log: &'a Logger,
    plugins: PathBuf,
    known: BTreeMap<String, Known>,
    listings: BTreeMap<String, Vec<listing::Entry>>,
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

    /// Each known marketplace's name and repository.
    pub(super) fn known(&self) -> BTreeMap<String, Option<String>> {
        self.known
            .iter()
            .map(|(name, known)| (name.clone(), listing::repository(&known.source)))
            .collect()
    }

    /// Where plugin `name` from marketplace `market` comes from, and its listed description.
    pub(super) fn source(&mut self, name: &str, market: &str) -> (PluginSource, Option<String>) {
        let repository = self
            .known
            .get(market)
            .and_then(|known| listing::repository(&known.source));
        let entry = self.listing(market).iter().find(|entry| entry.name == name);
        let plugin = entry.and_then(|entry| entry.location(repository.as_deref()));
        let description = entry.and_then(|entry| entry.description.clone());
        let source = PluginSource::Marketplace {
            name: market.to_owned(),
            repository,
            plugin,
        };
        (source, description)
    }

    fn listing(&mut self, market: &str) -> &[listing::Entry] {
        if !self.listings.contains_key(market) {
            let clone = self
                .known
                .get(market)
                .and_then(|known| known.install_location.clone())
                .unwrap_or_else(|| self.plugins.join("marketplaces").join(market));
            let entries = listing::read(&clone, PluginAgent::ClaudeCode, self.log);
            self.listings.insert(market.to_owned(), entries);
        }
        self.listings.get(market).map_or(&[], Vec::as_slice)
    }
}
