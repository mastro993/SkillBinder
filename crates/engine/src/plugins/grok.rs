//! Grok Build's row, confirmed against Grok 1.0.98's `--help` and real installs. Its folder is
//! `GROK_HOME`, else `~/.grok`. `installed-plugins/registry.json` (version 1) records each
//! installed repository: its folder, the plugins in it (each with its `subdir` and `version`),
//! how it was fetched (`Git` with the plugin's own repository and folder, or `Local`, copied from
//! the marketplace's clone), and the marketplace with the plugin's folder in it. `config.toml`
//! lists the added marketplaces in `[[marketplace.sources]]`, and turns plugins on in
//! `[plugins].enabled` and off in `[plugins].disabled`, which wins; a plugin in neither is off.
//! `grok plugin install <p>@<m> --trust` installs from a marketplace, `--trust` skipping the
//! prompt P11's dialog replaces; `update` and `uninstall` take the plugin's name, `--confirm`
//! skipping uninstall's question for a repository with several plugins, which the app's
//! confirmation (A1) answers. `grok plugin marketplace add` takes a marketplace's repository.
//! The formats are undocumented; the tests pin the shapes seen.

use super::{Installed, Records, json};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Registry {
    version: u32,
    #[serde(default)]
    repos: BTreeMap<String, Repo>,
}

#[derive(Deserialize)]
struct Repo {
    kind: Kind,
    path: PathBuf,
    #[serde(default)]
    plugins: BTreeMap<String, Entry>,
    marketplace: Option<Marketplace>,
}

/// How the repository was fetched.
#[derive(Deserialize)]
#[serde(tag = "type")]
enum Kind {
    Git {
        url: String,
        subdir: Option<String>,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Entry {
    subdir: Option<String>,
    version: Option<String>,
}

#[derive(Deserialize)]
struct Marketplace {
    source_url_or_path: String,
    source_display_name: String,
    plugin_subdir: Option<String>,
}

#[derive(Deserialize, Default)]
struct Config {
    #[serde(default)]
    marketplace: Sources,
    #[serde(default)]
    plugins: Switches,
}

#[derive(Deserialize, Default)]
struct Sources {
    #[serde(default)]
    sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    name: String,
    git: Option<String>,
}

#[derive(Deserialize, Default)]
struct Switches {
    #[serde(default)]
    enabled: Vec<String>,
    #[serde(default)]
    disabled: Vec<String>,
}

impl Switches {
    /// Grok loads plugin `name` only while `enabled` lists it and `disabled` doesn't, each by
    /// name or by full ID, `<scope>/<hash>/<name>`.
    fn off(&self, name: &str) -> bool {
        let names = |list: &[String]| {
            list.iter()
                .any(|entry| entry == name || entry.rsplit('/').next() == Some(name))
        };
        names(&self.disabled) || !names(&self.enabled)
    }
}

/// `grok plugin install <key> --trust`, `update <key>`, `uninstall <key> --confirm`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let arguments: Vec<&str> = match action {
        PluginAction::Install => vec!["plugin", "install", key, "--trust"],
        PluginAction::Update => vec!["plugin", "update", key],
        PluginAction::Uninstall => vec!["plugin", "uninstall", key, "--confirm"],
    };
    Some(arguments.into_iter().map(str::to_owned).collect())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let home = places
        .variable("GROK_HOME")
        .unwrap_or_else(|| places.home.join(".grok"));
    let path = home.join("config.toml");
    let config: Config = match json::bytes(&path)? {
        Some(bytes) => toml::from_str(&String::from_utf8_lossy(&bytes)).map_err(|error| {
            json::unreadable().because(format_args!("parsing {}: {error}", path.display()))
        })?,
        None => Config::default(),
    };
    let marketplaces = config
        .marketplace
        .sources
        .into_iter()
        .map(|source| {
            let repository = source.git.filter(|_| claude_format(&source.name));
            (source.name, repository)
        })
        .collect();
    let Some(registry) = json::read::<Registry>(&home.join("installed-plugins/registry.json"))?
    else {
        return Ok(Records {
            installed: Vec::new(),
            marketplaces,
        });
    };
    if registry.version != 1 {
        return Err(json::unreadable().because(format_args!(
            "registry.json is version {}, not 1",
            registry.version
        )));
    }
    let mut installed = Vec::new();
    for repo in registry.repos.into_values() {
        for (name, entry) in &repo.plugins {
            let source = match &repo.marketplace {
                Some(market) => PluginSource::Marketplace {
                    name: market.source_display_name.clone(),
                    repository: remote(&market.source_url_or_path)
                        .filter(|_| claude_format(&market.source_display_name)),
                    plugin: location(&repo.kind, market),
                },
                None => match &repo.kind {
                    Kind::Git { url, subdir } => PluginSource::Git(PluginLocation {
                        repository: url.clone(),
                        path: folder(subdir.as_deref()),
                        git_ref: None,
                    }),
                    Kind::Other => PluginSource::Local,
                },
            };
            installed.push(Installed {
                name: name.clone(),
                key: name.clone(),
                source,
                install: PluginInstall {
                    agent: PluginAgent::Grok,
                    version: entry.version.clone(),
                    off: config.plugins.off(name),
                },
                root: entry
                    .subdir
                    .as_ref()
                    .map_or_else(|| repo.path.clone(), |subdir| repo.path.join(subdir)),
                listed_description: None,
            });
        }
    }
    Ok(Records {
        installed,
        marketplaces,
    })
}

/// A marketplace source that is a repository rather than a local folder.
fn remote(source: &str) -> Option<String> {
    (!source.starts_with(['/', '.', '~']) && !Path::new(source).is_absolute())
        .then(|| source.to_owned())
}

/// Whether a marketplace Grok names `name` is a Claude-format one other agents can add: Grok
/// names those by their listing, which Claude Code requires in kebab case, while its own
/// marketplaces, such as the built-in `xAI Official`, go by a display name and list their plugins
/// in `.grok-plugin/marketplace.json`, which no other agent reads.
fn claude_format(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
}

/// Where a marketplace plugin lives: the repository Grok fetched it from, else its folder in the
/// marketplace's own; a marketplace in a local folder gives none.
fn location(kind: &Kind, market: &Marketplace) -> Option<PluginLocation> {
    let (repository, path) = match kind {
        Kind::Git { url, subdir } => (url.clone(), subdir),
        Kind::Other => (remote(&market.source_url_or_path)?, &market.plugin_subdir),
    };
    Some(PluginLocation {
        repository,
        path: folder(path.as_deref()),
        git_ref: None,
    })
}

/// A folder of a repository as Grok writes it, `./x/` or `x`, as `x`; the root is `None`.
fn folder(path: Option<&str>) -> Option<String> {
    path.map(|path| path.trim_matches('/').trim_start_matches("./"))
        .filter(|path| !path.is_empty() && *path != ".")
        .map(str::to_owned)
}
