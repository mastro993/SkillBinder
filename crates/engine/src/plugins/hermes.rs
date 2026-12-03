//! Hermes Agent's row, confirmed against Hermes Agent 0.23.6's `--help` and a real install,
//! enable, disable, update, and remove. Its home is `HERMES_HOME`, else `~/.hermes`. Each plugin is
//! a folder of `plugins/`; the row lists the Agent Plugins packages, a root `plugin.json` without
//! Hermes' own `plugin.yaml`, since a native plugin is Python code that registers its skills when
//! it runs (P10). `plugins/.install-metadata.json` records, by name, the repository an install
//! came from and whether it is pinned to a commit, which `hermes plugins update` never moves (A10).
//! A plugin is on only while `plugins.enabled` in `config.yaml` names it and `plugins.disabled`
//! doesn't. `hermes plugins install <url>` takes a repository whose root holds the package, with
//! `--enable` and `--yes-deps` because the install dialog asked instead (P11); Hermes' own security
//! scan may still refuse a plugin, and its error shows. `update` and `remove` take the name.

use super::{Installed, Records, json, manifest, merge::address, yaml};
use crate::{logging::Logger, places::Places, storage};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{collections::BTreeMap, fs, io::ErrorKind};

/// An Agent Plugins package's manifest, which a folder must hold to be listed.
const MANIFEST: &str = "plugin.json";

#[derive(Deserialize)]
struct Metadata {
    #[serde(default)]
    source: String,
    #[serde(default)]
    pinned: bool,
    revision: Option<String>,
}

/// `hermes plugins install <url> --enable --yes-deps`, `update <name>`, `remove <name>`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let arguments: &[&str] = match action {
        PluginAction::Install => &["install", key, "--enable", "--yes-deps"],
        PluginAction::Update => &["update", key],
        PluginAction::Uninstall => &["remove", key],
    };
    let plugins = std::iter::once("plugins").chain(arguments.iter().copied());
    Some(plugins.map(str::to_owned).collect())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let home = places
        .home_variable("HERMES_HOME")
        .unwrap_or_else(|| places.home.join(".hermes"));
    let plugins = home.join("plugins");
    let mut folders: Vec<_> = match fs::read_dir(&plugins) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                let native = ["plugin.yaml", "plugin.yml"]
                    .iter()
                    .any(|f| path.join(f).exists());
                path.join(MANIFEST).is_file() && !native
            })
            .collect(),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(storage::error_at("listing", &plugins)(error)),
    };
    folders.sort();
    let mut metadata: BTreeMap<String, Metadata> =
        json::read(&plugins.join(".install-metadata.json"))?.unwrap_or_default();
    let config = yaml::read(&home.join("config.yaml"))?.unwrap_or(yaml_rust2::Yaml::Null);
    let enabled = yaml::strings(&config["plugins"], "enabled");
    let disabled = yaml::strings(&config["plugins"], "disabled");
    let mut installed = Vec::new();
    for root in folders {
        let Some(folder) = root.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let about = manifest::about(&root, &[MANIFEST]);
        let source = match metadata.remove(&folder) {
            Some(record) if repository(&record.source) => PluginSource::Git(PluginLocation {
                repository: address(&record.source),
                path: None,
                git_ref: record.revision.filter(|_| record.pinned),
            }),
            _ => PluginSource::Local,
        };
        let off = !enabled.contains(&folder.as_str()) || disabled.contains(&folder.as_str());
        installed.push(Installed {
            name: about.name.unwrap_or_else(|| folder.clone()),
            key: folder,
            source,
            install: PluginInstall {
                agent: PluginAgent::HermesAgent,
                version: about.version,
                off,
            },
            root,
            listed_description: about.description,
        });
    }
    Ok(Records {
        installed,
        marketplaces: Default::default(),
    })
}

/// Whether an install's `source` is a repository: a Git URL, an SSH address, or GitHub's
/// `owner/repo`; anything else, such as a folder, is local.
fn repository(source: &str) -> bool {
    let parts: Vec<_> = source.split('/').collect();
    let github = parts.len() == 2
        && parts.iter().all(|part| !part.is_empty())
        && !source.starts_with(['.', '~']);
    source.contains("://") || source.starts_with("git@") || github
}

#[cfg(test)]
mod tests {
    use super::repository;

    #[test]
    fn a_repository_source_is_a_url_an_ssh_address_or_owner_and_repo() {
        assert!(repository(
            "https://github.com/Adkid-Zephyr/anti-defensive-writing-Skill.git"
        ));
        assert!(repository("git@github.com:northwind/hermes-kit.git"));
        assert!(repository("northwind/hermes-kit"));
        assert!(!repository("/work/hermes-kit"));
        assert!(!repository("./hermes-kit"));
        assert!(!repository(""));
    }
}
