//! Goose's row, confirmed against Goose 1.61.1's `--help`, a real install and update, and its
//! source, aaif-goose/goose `66a0e6ce` (`crates/goose/src/plugins`). Goose installs a plugin in a
//! folder of `.agents/plugins/` under `GOOSE_PATH_ROOT`, else home, named after the plugin, with
//! `.goose-plugin-install.json` saying where it came from (`source`, `source_type` `git` or
//! `local`); its name, version, and description are its Agent Plugins manifest's or its Gemini
//! extension manifest's. No other row reads that folder. A plugin is off when the `plugins` map in
//! Goose's `config.yaml` (`config/` under `GOOSE_PATH_ROOT`, else `Block\goose\config` in
//! `%APPDATA%` on Windows and `goose/` in `XDG_CONFIG_HOME` or `~/.config` elsewhere) sets its
//! folder's `enabled` false, or when `disabledPlugins` in `.config/goose/settings.json` under
//! `GOOSE_PATH_ROOT`, else home, on every platform, names it. `goose plugin install <url>` takes a
//! repository whose root holds either manifest, and `update` the plugin's name; Goose has no
//! uninstall, so no Uninstall (A8).

use super::{Installed, Records, json, manifest, merge::address, yaml};
use crate::{logging::Logger, places::Places, storage};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// The files that name a plugin, in the order Goose reads them.
const ABOUT: [&str; 4] = [
    ".goose-plugin/plugin.json",
    ".plugin/plugin.json",
    "plugin.json",
    "gemini-extension.json",
];
/// Where an install came from.
const METADATA: &str = ".goose-plugin-install.json";

#[derive(Deserialize)]
struct Metadata {
    #[serde(default)]
    source: String,
    #[serde(default)]
    source_type: String,
}

#[derive(Deserialize, Default)]
struct Settings {
    #[serde(default, rename = "disabledPlugins")]
    disabled: Vec<String>,
}

/// `goose plugin install <url>` and `update <name>`; no uninstall.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Update => "update",
        PluginAction::Uninstall => return None,
    };
    Some(["plugin", verb, key].map(str::to_owned).into())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let root = places
        .variable("GOOSE_PATH_ROOT")
        .filter(|path| path.is_absolute());
    let plugins = root
        .as_ref()
        .unwrap_or(&places.home)
        .join(".agents")
        .join("plugins");
    let mut folders: Vec<_> = match fs::read_dir(&plugins) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.join(METADATA).is_file() || ABOUT.iter().any(|file| path.join(file).is_file())
            })
            .collect(),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(storage::error_at("listing", &plugins)(error)),
    };
    folders.sort();
    let config = match &root {
        Some(root) => root.join("config"),
        None => config_folder(places),
    };
    let config = yaml::read(&config.join("config.yaml"))?.unwrap_or(yaml_rust2::Yaml::Null);
    let settings: Settings = json::read(
        &root
            .as_ref()
            .unwrap_or(&places.home)
            .join(".config/goose/settings.json"),
    )?
    .unwrap_or_default();
    let mut installed = Vec::new();
    for folder in folders {
        let Some(name) = folder.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let metadata: Option<Metadata> = json::read(&folder.join(METADATA))?;
        let source = match metadata {
            Some(metadata) if metadata.source_type == "git" => PluginSource::Git(PluginLocation {
                repository: address(&metadata.source),
                path: None,
                git_ref: None,
            }),
            _ => PluginSource::Local,
        };
        let about = manifest::about(&folder, &ABOUT);
        let off = turned_off(&config, &folder) || settings.disabled.contains(&name);
        installed.push(Installed {
            key: name.clone(),
            name,
            source,
            install: PluginInstall {
                agent: PluginAgent::Goose,
                version: about.version,
                off,
            },
            root: folder,
            listed_description: about.description,
        });
    }
    Ok(Records {
        installed,
        marketplaces: Default::default(),
    })
}

/// Goose's config folder without `GOOSE_PATH_ROOT`: etcetera's app strategy for author `Block`
/// and app `goose`, which is Windows' on Windows and XDG's everywhere else, macOS included.
fn config_folder(places: &Places) -> PathBuf {
    if cfg!(windows) {
        places
            .variable("APPDATA")
            .unwrap_or_else(|| places.home.join("AppData").join("Roaming"))
            .join("Block")
            .join("goose")
            .join("config")
    } else {
        places
            .variable("XDG_CONFIG_HOME")
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| places.home.join(".config"))
            .join("goose")
    }
}

/// Whether `config.yaml`'s `plugins` map, keyed by each plugin's folder as Goose spells it (each
/// part joined with the platform's separator), turns `folder` off.
fn turned_off(config: &yaml_rust2::Yaml, folder: &Path) -> bool {
    config["plugins"][folder.to_string_lossy().as_ref()]["enabled"].as_bool() == Some(false)
}
