//! Qwen Code's row, which calls a plugin an extension, confirmed against Qwen Code 0.29.2's
//! `--help` and real installs in a throwaway home: `extensions install
//! anthropics/claude-plugins-official:frontend-design --consent`, `disable`, `update`, `uninstall`,
//! and `sources add`. Its folder is `QWEN_HOME`, else `~/.qwen`. Each extension is a folder of
//! `extensions/`, holding `qwen-extension.json` (name, version, description) and
//! `.qwen-extension-install.json`: where it came from (`source`, `type`; a repository given as
//! `owner/repo` is recorded as its GitHub URL) and, for one converted from a Claude plugin, its
//! marketplace's whole `marketplace.json` (`marketplaceConfig`) with the plugin's name. A converted
//! plugin keeps its `.claude-plugin/plugin.json` and `skills/`.
//! `extensions/extension-enablement.json` holds each extension's activation rules, the last rule
//! matching the home folder winning, and `extensions/marketplaces.json` the marketplaces added.
//! `qwen extensions install <owner/repo>:<p> --consent` reads the marketplace from its repository,
//! so none is added first, `--consent` skipping the prompt P11's dialog replaces. Qwen Code fetches
//! that `marketplace.json` only from GitHub, and not over SSH, so the repository is given as
//! `owner/repo`, and a marketplace on another host has no source for it. `update` and `uninstall`
//! take the extension's name. `update` exits 0 even when it fails, so the command reads
//! the version back. The formats are undocumented; the tests pin the shapes seen.

use super::{Installed, Records, json, listing};
use crate::{logging::Logger, places::Places, storage};
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::*;
use std::{collections::BTreeMap, fs, path::Path};

/// The GitHub `owner/repo` of marketplace `repository`, however an agent recorded it: `owner/repo`,
/// an HTTPS URL, or an SSH address. `None` for another host, whose marketplace Qwen Code can't read.
pub(super) fn repository(repository: &str) -> Option<String> {
    let url = repository_url(repository);
    let path = url.strip_prefix("https://github.com/")?;
    (path.split('/').count() == 2).then(|| path.to_owned())
}

#[derive(Deserialize)]
struct Manifest {
    name: Option<String>,
    version: Option<String>,
    description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Install {
    source: String,
    #[serde(rename = "type")]
    kind: String,
    plugin_name: Option<String>,
    marketplace_config: Option<Value>,
}

/// The marketplace a converted plugin came from, as its `marketplace.json` names it.
#[derive(Deserialize)]
struct Market {
    name: String,
    #[serde(default)]
    plugins: Vec<listing::Entry>,
}

#[derive(Deserialize)]
struct Known {
    name: String,
    source: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct Rules {
    #[serde(default)]
    overrides: Vec<String>,
}

/// `qwen extensions install <key> --consent`, `update <key>`, `uninstall <key>`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let arguments: Vec<&str> = match action {
        PluginAction::Install => vec!["extensions", "install", key, "--consent"],
        PluginAction::Update => vec!["extensions", "update", key],
        PluginAction::Uninstall => vec!["extensions", "uninstall", key],
    };
    Some(arguments.into_iter().map(str::to_owned).collect())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let extensions = places
        .variable("QWEN_HOME")
        .unwrap_or_else(|| places.home.join(".qwen"))
        .join("extensions");
    let known: Vec<Known> = json::read(&extensions.join("marketplaces.json"))?.unwrap_or_default();
    let marketplaces = known
        .into_iter()
        .map(|known| {
            let repository = (known.kind != "local").then_some(known.source);
            (known.name, repository)
        })
        .collect();
    let rules: BTreeMap<String, Rules> =
        json::read(&extensions.join("extension-enablement.json"))?.unwrap_or_default();
    let home = places.home.display().to_string();
    let mut installed = Vec::new();
    for folder in folders(&extensions)? {
        let Some(install) = json::read::<Install>(&folder.join(".qwen-extension-install.json"))?
        else {
            continue;
        };
        let manifest = json::read::<Manifest>(&folder.join("qwen-extension.json"))?;
        let folder_name = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        let (version, description, manifest_name) = match manifest {
            Some(manifest) => (manifest.version, manifest.description, manifest.name),
            None => (None, None, None),
        };
        let Some(name) = manifest_name
            .or_else(|| install.plugin_name.clone())
            .or(folder_name)
        else {
            continue;
        };
        let off = rules
            .get(&name)
            .is_some_and(|rules| !enabled(&rules.overrides, &home));
        installed.push(Installed {
            source: source(&install),
            key: name.clone(),
            name,
            install: PluginInstall {
                agent: PluginAgent::QwenCode,
                version,
                off,
            },
            root: folder,
            listed_description: description,
        });
    }
    Ok(Records {
        installed,
        marketplaces,
    })
}

/// The extensions' folders, in name order; none when there is no `extensions` folder.
fn folders(extensions: &Path) -> AppResult<Vec<std::path::PathBuf>> {
    let entries = match fs::read_dir(extensions) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(storage::error_at("reading", extensions)(error)),
    };
    let mut folders: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    Ok(folders)
}

/// Where an extension came from: a Claude marketplace, whose repository Qwen Code fetched its
/// listing from, a repository, an npm package, or a folder.
fn source(install: &Install) -> PluginSource {
    let market = install
        .marketplace_config
        .as_ref()
        .and_then(|config| serde_json::from_value::<Market>(config.clone()).ok());
    match (market, &install.plugin_name) {
        (Some(market), Some(plugin)) => {
            // A marketplace in a local folder has no repository.
            let repository = (!matches!(install.kind.as_str(), "local" | "link"))
                .then(|| install.source.clone());
            let location = market
                .plugins
                .iter()
                .find(|entry| &entry.name == plugin)
                .and_then(|entry| entry.location(repository.as_deref()));
            PluginSource::Marketplace {
                name: market.name,
                repository,
                plugin: location,
            }
        }
        _ => match install.kind.as_str() {
            "git" | "github-release" => PluginSource::Git(PluginLocation {
                repository: install.source.clone(),
                path: None,
                git_ref: None,
            }),
            "npm" => PluginSource::Npm(install.source.clone()),
            _ => PluginSource::Local,
        },
    }
}

/// Whether activation `rules` leave an extension on in `home`: the last rule matching it wins,
/// `!` turning it off, a trailing `*` also matching every folder below, and none matching
/// leaving it on.
fn enabled(rules: &[String], home: &str) -> bool {
    let home = home.trim_end_matches('/');
    rules
        .iter()
        .rev()
        .find_map(|rule| {
            let (on, path) = match rule.strip_prefix('!') {
                Some(path) => (false, path),
                None => (true, rule.as_str()),
            };
            let matches = match path.strip_suffix('*') {
                Some(base) => {
                    let base = base.trim_end_matches('/');
                    home == base || home.starts_with(&format!("{base}/"))
                }
                None => path.trim_end_matches('/') == home,
            };
            matches.then_some(on)
        })
        .unwrap_or(true)
}
