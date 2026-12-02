//! Droid's row, confirmed against Droid 1.25.0's `--help` and real installs in a throwaway home:
//! `plugin marketplace add` of `anthropics/claude-plugins-official` and `mastro993/fstack`, then
//! `install`, `update`, and `uninstall` at `--scope user`. Its folder is `~/.factory`. Each install
//! is a file of `plugins/installed_plugins/` holding its `pluginId` (`<p>@<m>`) and `entry` (scope,
//! install folder, and the commit installed as `version`); the release is in the converted copy's
//! `.factory-plugin/plugin.json`. Each marketplace is a file of `plugins/known_marketplaces/`
//! with its repository and clone. Droid names a marketplace after its repository's last path
//! segment, so `mastro993/fstack`, whose listing calls itself `fedemas`, is `fstack`: the row
//! lists it by the listing's name, as other agents do, and installs `<p>@<repository's segment>`,
//! so a marketplace Droid knows from a folder, with no repository, offers no Install.
//! A plugin loads only while `enabledPlugins` in `settings.json` is `true`. `droid plugin
//! install|update|uninstall <p>@<m> --scope user` and `droid plugin marketplace add <repository>`
//! ask nothing. Older versions' single `installed_plugins.json` and `known_marketplaces.json`,
//! which Droid migrates when it next runs, are not read. The formats are undocumented; the tests
//! pin the shapes seen.

use super::{Installed, Records, json, listing};
use crate::{
    logging::{Area, Level, Logger},
    places::Places,
    storage,
};
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::*;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Install {
    plugin_id: String,
    entry: InstallEntry,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstallEntry {
    scope: String,
    install_path: PathBuf,
    version: Option<String>,
}

#[derive(Deserialize)]
struct Known {
    name: String,
    entry: KnownEntry,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KnownEntry {
    source: Value,
    install_location: Option<PathBuf>,
}

/// A marketplace's own listing, which names it as other agents do.
#[derive(Deserialize)]
struct Listing {
    name: String,
    #[serde(default)]
    plugins: Vec<listing::Entry>,
}

#[derive(Deserialize)]
struct Release {
    version: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Settings {
    #[serde(default)]
    enabled_plugins: BTreeMap<String, Value>,
}

/// A marketplace Droid knows, under its listing's name.
struct Market {
    name: String,
    repository: Option<String>,
    plugins: Vec<listing::Entry>,
}

/// `droid plugin install|update|uninstall <key> --scope user`.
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

/// The name Droid gives the marketplace it adds from `repository`: its last path segment,
/// without `.git`.
pub(super) fn marketplace_name(repository: &str) -> &str {
    let last = repository
        .trim_end_matches('/')
        .rsplit(['/', ':'])
        .next()
        .unwrap_or(repository);
    last.strip_suffix(".git").unwrap_or(last)
}

pub(super) fn read(places: &Places, log: &Logger) -> AppResult<Records> {
    let home = places.home.join(".factory");
    let plugins = home.join("plugins");
    let mut markets = BTreeMap::new();
    for path in files(&plugins.join("known_marketplaces"))? {
        let Some(known) = json::read::<Known>(&path)? else {
            continue;
        };
        let clone = known
            .entry
            .install_location
            .unwrap_or_else(|| plugins.join("marketplaces").join(&known.name));
        let listing = read_listing(&clone, log);
        let market = Market {
            name: listing
                .as_ref()
                .map_or(known.name.clone(), |l| l.name.clone()),
            repository: listing::repository(&known.entry.source),
            plugins: listing.map(|l| l.plugins).unwrap_or_default(),
        };
        markets.insert(known.name, market);
    }
    let settings: Settings = json::read(&home.join("settings.json"))?.unwrap_or_default();
    let mut installed = Vec::new();
    for path in files(&plugins.join("installed_plugins"))? {
        let Some(install) = json::read::<Install>(&path)? else {
            continue;
        };
        // Project scope belongs to one project, never listed (P4).
        if install.entry.scope != "user" {
            continue;
        }
        let key = install.plugin_id;
        let (name, market) = key
            .rsplit_once('@')
            .map_or((key.as_str(), None), |(name, market)| (name, Some(market)));
        let (source, listed_description) = match market.and_then(|m| markets.get(m)) {
            Some(market) => {
                let entry = market.plugins.iter().find(|entry| entry.name == name);
                let source = PluginSource::Marketplace {
                    name: market.name.clone(),
                    repository: market.repository.clone(),
                    plugin: entry.and_then(|e| e.location(market.repository.as_deref())),
                };
                (source, entry.and_then(|e| e.description.clone()))
            }
            None => (PluginSource::Local, None),
        };
        let root = install.entry.install_path;
        let release = json::read::<Release>(&root.join(".factory-plugin/plugin.json"))
            .ok()
            .flatten()
            .and_then(|release| release.version);
        installed.push(Installed {
            name: name.to_owned(),
            source,
            install: PluginInstall {
                agent: PluginAgent::Droid,
                version: release.or(install.entry.version),
                off: settings.enabled_plugins.get(&key) != Some(&Value::Bool(true)),
            },
            key,
            root,
            listed_description,
        });
    }
    Ok(Records {
        installed,
        marketplaces: markets
            .into_values()
            .map(|market| (market.name, market.repository))
            .collect(),
    })
}

/// The listing of the marketplace cloned at `clone`; one that can't be read is logged, and the
/// marketplace keeps Droid's name for it.
fn read_listing(clone: &Path, log: &Logger) -> Option<Listing> {
    json::read::<Listing>(&clone.join(".claude-plugin/marketplace.json")).unwrap_or_else(|error| {
        log.event(Level::Warn, Area::Plugins, "marketplace unreadable")
            .field("agent", PluginAgent::Droid.id())
            .error(&error);
        None
    })
}

/// The `.json` files of `folder`, in name order; none when there is no such folder.
fn files(folder: &Path) -> AppResult<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(storage::error_at("reading", folder)(error)),
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json") && path.is_file())
        .collect();
    files.sort();
    Ok(files)
}
