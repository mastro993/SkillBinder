//! Marketplaces recorded as Claude Code records them, as Qoder, Kode, and CodeBuddy do too: each
//! one's repository from `known_marketplaces.json`, and where each of its plugins lives from its
//! clone's listing (design T4).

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

/// The marketplaces an agent knows from a `known_marketplaces.json` in Claude Code's format, as
/// Claude Code, Qoder, Kode, and CodeBuddy write it, each listing read once.
pub(in crate::plugins) struct Marketplaces<'a> {
    agent: PluginAgent,
    log: &'a Logger,
    plugins: PathBuf,
    known: BTreeMap<String, Known>,
    listings: BTreeMap<String, Vec<listing::Entry>>,
}

impl<'a> Marketplaces<'a> {
    pub(in crate::plugins) fn read(
        plugins: &Path,
        agent: PluginAgent,
        log: &'a Logger,
    ) -> AppResult<Self> {
        Ok(Self {
            agent,
            log,
            plugins: plugins.to_owned(),
            known: json::read(&plugins.join("known_marketplaces.json"))?.unwrap_or_default(),
            listings: BTreeMap::new(),
        })
    }

    /// Each known marketplace's name and repository.
    pub(in crate::plugins) fn known(&self) -> BTreeMap<String, Option<String>> {
        self.known
            .iter()
            .map(|(name, known)| (name.clone(), listing::repository(&known.source)))
            .collect()
    }

    /// Where plugin `name` from marketplace `market` comes from, and its listed description.
    pub(in crate::plugins) fn source(
        &mut self,
        name: &str,
        market: &str,
    ) -> (PluginSource, Option<String>) {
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
            let entries = listing::read(&clone, self.agent, self.log);
            self.listings.insert(market.to_owned(), entries);
        }
        self.listings.get(market).map_or(&[], Vec::as_slice)
    }
}
