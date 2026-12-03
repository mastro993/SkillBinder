//! Cortex Code's row, confirmed against Cortex Code 1.2.58's `--help` and a real install, disable,
//! update, and uninstall with no Snowflake connection. Its home is `CORTEX_HOME`, else
//! `cortex` in `SNOWFLAKE_HOME`, else `~/.snowflake/cortex`. `plugins/registry.json` lists each
//! managed plugin by name, installed in `plugins/<name>/`: its `source`, written
//! `github:<owner>/<repo>[/<folder>]#<ref>` for GitHub and `<url>[:<folder>]#<ref>` for another
//! Git host, and `active`, false once turned off. A plugin from a Snowflake catalog or a folder has
//! no source another agent can install from. `cortex plugin install <url>` takes a repository
//! holding a Claude manifest, with `--allow-mcp-servers` because the install dialog named its MCP
//! servers (P11); `update` and `uninstall` take the plugin's name.

use super::{Installed, Records, json, manifest, merge::address};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{collections::BTreeMap, path::PathBuf};

/// The manifests that name a plugin, in the order Cortex Code looks for them.
const ABOUT: [&str; 2] = [".cortex-plugin/plugin.json", ".claude-plugin/plugin.json"];

#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    source: String,
    #[serde(default = "on")]
    active: bool,
}

fn on() -> bool {
    true
}

/// `cortex plugin install <url> --allow-mcp-servers`, `update <name>`, `uninstall <name>`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let arguments: &[&str] = match action {
        PluginAction::Install => &["install", key, "--allow-mcp-servers"],
        PluginAction::Update => &["update", key],
        PluginAction::Uninstall => &["uninstall", key],
    };
    let plugin = std::iter::once("plugin").chain(arguments.iter().copied());
    Some(plugin.map(str::to_owned).collect())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let plugins = home(places).join("plugins");
    let registry: BTreeMap<String, Entry> =
        json::read(&plugins.join("registry.json"))?.unwrap_or_default();
    let installed = registry
        .into_iter()
        .map(|(name, entry)| {
            let root = plugins.join(&name);
            let about = manifest::about(&root, &ABOUT);
            Installed {
                key: name.clone(),
                name,
                source: source(&entry.source),
                install: PluginInstall {
                    agent: PluginAgent::Cortex,
                    version: about.version,
                    off: !entry.active,
                },
                root,
                listed_description: about.description,
            }
        })
        .collect();
    Ok(Records {
        installed,
        marketplaces: Default::default(),
    })
}

fn home(places: &Places) -> PathBuf {
    places.home_variable("CORTEX_HOME").unwrap_or_else(|| {
        places
            .home_variable("SNOWFLAKE_HOME")
            .unwrap_or_else(|| places.home.join(".snowflake"))
            .join("cortex")
    })
}

/// Where a registry `source` says the plugin lives; any other source is local.
fn source(source: &str) -> PluginSource {
    let (spec, git_ref) = match source.rsplit_once('#') {
        Some((spec, git_ref)) => (spec, Some(git_ref.to_owned())),
        None => (source, None),
    };
    let (repository, path) = if let Some(github) = spec.strip_prefix("github:") {
        let mut parts = github.splitn(3, '/');
        let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
            return PluginSource::Local;
        };
        (format!("{owner}/{repo}"), parts.next().map(str::to_owned))
    } else if ["https://", "http://", "ssh://", "git://", "git@"]
        .iter()
        .any(|scheme| spec.starts_with(scheme))
    {
        // Cortex Code writes a Git URL ending `.git`, then `:<folder>` when it names one.
        match spec.split_once(".git:") {
            Some((url, path)) => (format!("{url}.git"), Some(path.to_owned())),
            None => (spec.to_owned(), None),
        }
    } else {
        return PluginSource::Local;
    };
    PluginSource::Git(PluginLocation {
        repository: address(&repository),
        path: path.filter(|path| !path.is_empty()),
        git_ref,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_sources_name_their_repository_and_folder() {
        let location = |written: &str| match source(written) {
            PluginSource::Git(location) => Some((location.repository, location.path)),
            _ => None,
        };
        let fstack = Some(("github.com/mastro993/fstack".to_owned(), None));
        assert_eq!(location("github:mastro993/fstack#main"), fstack);
        assert_eq!(
            location("https://github.com/mastro993/fstack.git#main"),
            fstack
        );
        assert_eq!(
            location("github:anthropics/claude-plugins-official/plugins/frontend-design#main"),
            Some((
                "github.com/anthropics/claude-plugins-official".to_owned(),
                Some("plugins/frontend-design".to_owned())
            ))
        );
        assert_eq!(
            location("https://git.example.com/northwind/kit.git:plugins/review#v2"),
            Some((
                "git.example.com/northwind/kit".to_owned(),
                Some("plugins/review".to_owned())
            ))
        );
        assert_eq!(location("DB.SCHEMA.REVIEW_KIT"), None);
        assert_eq!(location("snow://skill_catalog/DB.SCHEMA.KIT#1"), None);
        assert_eq!(location("/work/review-kit"), None);
    }
}
