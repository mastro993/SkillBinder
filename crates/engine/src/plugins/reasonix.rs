//! Reasonix's row, confirmed against Reasonix 2.61.0's `--help` and a real install, disable,
//! enable, and remove. `~/.reasonix/plugin-packages.json` (version 1) lists each plugin package:
//! its `name`, `source` (a GitHub repository's URL, a `/tree/<ref>/<folder>` URL for a folder of
//! one, or a local folder), `root` under `~/.reasonix`, `version`, `description`, and `enabled`.
//! `reasonix plugin install <url> --yes` takes a GitHub repository holding a Claude Code or Codex
//! plugin, `--yes` because the install dialog asked instead (P11); `remove <name> --yes` takes the
//! plugin's name. Reasonix has no update, so no Update (A8).

use super::{Installed, Records, json, merge::address};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;

/// The only version of `plugin-packages.json` read.
const VERSION: u32 = 1;

#[derive(Deserialize)]
struct Packages {
    version: u32,
    #[serde(default)]
    plugins: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    #[serde(default)]
    source: String,
    root: String,
    version: Option<String>,
    description: Option<String>,
    #[serde(default = "on")]
    enabled: bool,
}

fn on() -> bool {
    true
}

/// `reasonix plugin install <url> --yes` and `remove <name> --yes`; no update.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Update => return None,
        PluginAction::Uninstall => "remove",
    };
    Some(["plugin", verb, key, "--yes"].map(str::to_owned).into())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let home = places.home.join(".reasonix");
    let Some(packages) = json::read::<Packages>(&home.join("plugin-packages.json"))? else {
        return Ok(Records::default());
    };
    if packages.version != VERSION {
        return Err(json::unreadable().because(format_args!(
            "plugin-packages.json is version {}, not {VERSION}",
            packages.version
        )));
    }
    let installed = packages
        .plugins
        .into_iter()
        .map(|package| Installed {
            key: package.name.clone(),
            source: source(&package.source),
            install: PluginInstall {
                agent: PluginAgent::Reasonix,
                version: package.version,
                off: !package.enabled,
            },
            root: home.join(&package.root),
            listed_description: package.description,
            name: package.name,
        })
        .collect();
    Ok(Records {
        installed,
        marketplaces: Default::default(),
    })
}

/// Where a package's `source` says it lives: a repository, a folder of one, or local.
fn source(source: &str) -> PluginSource {
    let spec = source.strip_prefix("git:").unwrap_or(source);
    let remote = source.starts_with("git:") || spec.contains("://") || spec.starts_with("git@");
    if !remote {
        return PluginSource::Local;
    }
    let (repository, git_ref, path) = match spec.split_once("/tree/") {
        Some((repository, rest)) => match rest.split_once('/') {
            Some((git_ref, path)) => (repository, Some(git_ref), Some(path)),
            None => (repository, Some(rest), None),
        },
        None => (spec, None, None),
    };
    PluginSource::Git(PluginLocation {
        repository: address(repository),
        path: path.map(|path| path.trim_end_matches('/').to_owned()),
        git_ref: git_ref.map(str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_sources_name_their_repository_and_folder() {
        let location = |written: &str| match source(written) {
            PluginSource::Git(location) => Some((location.repository, location.path)),
            _ => None,
        };
        let fstack = Some(("github.com/mastro993/fstack".to_owned(), None));
        assert_eq!(location("https://github.com/mastro993/fstack"), fstack);
        assert_eq!(location("git:github.com/mastro993/fstack"), fstack);
        assert_eq!(
            location(
                "https://github.com/anthropics/claude-plugins-official/tree/main/plugins/frontend-design"
            ),
            Some((
                "github.com/anthropics/claude-plugins-official".to_owned(),
                Some("plugins/frontend-design".to_owned())
            ))
        );
        assert_eq!(location("/work/review-kit"), None);
    }
}
