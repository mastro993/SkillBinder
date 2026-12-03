//! Matching installs across agents into plugins (A5, design T4): one plugin when names and
//! locations match, or, where an agent records no location, names and marketplace names, so an
//! install without one joins the plugin of its name and marketplace that has one. A local plugin
//! is also keyed by its agent, so two agents' local plugins of one name stay apart.

use super::{Files, Found, Installed, install_from::Formats, manifest};
use skillbinder_proto::*;
use std::collections::BTreeMap;

pub(super) fn found(installed: Vec<Installed>, errors: Vec<(PluginAgent, AppError)>) -> Found {
    let mut groups: BTreeMap<PluginId, Vec<Installed>> = BTreeMap::new();
    let (located, unlocated): (Vec<_>, Vec<_>) = installed
        .into_iter()
        .partition(|install| location(install).is_some());
    for install in located {
        groups.entry(identity(&install)).or_default().push(install);
    }
    for install in unlocated {
        let joined = marketplace(&install).and_then(|market| {
            groups.iter().find_map(|(id, group)| {
                group
                    .iter()
                    .any(|other| other.name == install.name && marketplace(other) == Some(market))
                    .then(|| id.clone())
            })
        });
        let id = joined.unwrap_or_else(|| identity(&install));
        groups.entry(id).or_default().push(install);
    }
    let mut found = Found {
        errors,
        ..Found::default()
    };
    for (id, mut installs) in groups {
        installs.sort_by_key(|install| install.install.agent);
        installs.dedup_by_key(|install| install.install.agent);
        let Some(first) = installs.first() else {
            continue;
        };
        let mut plugin = Plugin {
            id: id.clone(),
            name: first.name.clone(),
            description: String::new(),
            source: first.source.clone(),
            skills: Vec::new(),
            installs: installs.iter().map(|i| i.install.clone()).collect(),
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: installs
                .iter()
                .filter(|i| pinned(i))
                .map(|i| i.install.agent)
                .collect(),
        };
        // The newest install's folder says what the plugin holds.
        let newest = plugin.version().map(str::to_owned);
        let primary = installs
            .iter()
            .find(|i| i.install.version == newest)
            .unwrap_or(first);
        let contents = manifest::read(&primary.root);
        plugin.description = contents
            .description
            .or_else(|| primary.listed_description.clone())
            .unwrap_or_default();
        let mut files = Files {
            root: primary.root.clone(),
            skills: BTreeMap::new(),
            keys: installs
                .iter()
                .map(|i| (i.install.agent, i.key.clone()))
                .collect(),
            markets: installs
                .iter()
                .filter_map(|i| match &i.source {
                    PluginSource::Marketplace {
                        name, repository, ..
                    } => Some((name.clone(), repository.clone())),
                    _ => None,
                })
                .collect(),
            location: installs.iter().find_map(|i| location(i).cloned()),
            npm: installs.iter().find_map(|i| match &i.source {
                PluginSource::Npm(package) => Some(package.clone()),
                _ => None,
            }),
            formats: installs
                .iter()
                .map(|i| Formats::of(&i.root))
                .fold(Formats::default(), Formats::union),
            hooks: contents.hooks,
            mcp_servers: contents.mcp_servers,
        };
        for (slug, (skill, folder)) in contents.skills {
            plugin.skills.push(skill);
            files.skills.insert(slug, folder);
        }
        found.files.insert(id, files);
        found.plugins.push(plugin);
    }
    found
        .plugins
        .sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    found
}

/// Pi's install pins its version: a Git ref, or an npm spec with a version, which `pi update`
/// never moves (A10); so does Hermes Agent's install pinned to a commit, which its reader keeps as
/// the ref. No other agent's update is confirmed to leave a ref, so theirs keep Update.
fn pinned(install: &Installed) -> bool {
    if install.install.agent == PluginAgent::HermesAgent {
        return matches!(&install.source, PluginSource::Git(l) if l.git_ref.is_some());
    }
    if install.install.agent != PluginAgent::Pi {
        return false;
    }
    let versioned = |spec: &str| super::pi::npm_name(spec) != spec;
    match &install.source {
        PluginSource::Git(location) => location.git_ref.is_some(),
        PluginSource::Npm(_) => install.key.strip_prefix("npm:").is_some_and(versioned),
        PluginSource::Marketplace { .. } | PluginSource::Local => false,
    }
}

/// Where the install's plugin itself lives, when its agent records it.
fn location(install: &Installed) -> Option<&PluginLocation> {
    match &install.source {
        PluginSource::Marketplace {
            plugin: Some(location),
            ..
        }
        | PluginSource::Git(location) => Some(location),
        _ => None,
    }
}

/// The marketplace the install came from.
fn marketplace(install: &Installed) -> Option<&str> {
    match &install.source {
        PluginSource::Marketplace { name, .. } => Some(name),
        _ => None,
    }
}

fn identity(install: &Installed) -> PluginId {
    let name = &install.name;
    if let Some(location) = location(install) {
        return PluginId(format!("{name}@{}", location_key(location)));
    }
    PluginId(match &install.source {
        PluginSource::Marketplace { name: market, .. } => format!("{name}@{market}"),
        PluginSource::Npm(package) => format!("{name}@npm:{package}"),
        PluginSource::Git(_) | PluginSource::Local => {
            format!("{name}@local:{}", install.install.agent.id())
        }
    })
}

/// A location's repository and folder spelled one way, whether written `owner/repo`, as an
/// HTTPS URL, or as an SSH address.
pub(super) fn location_key(location: &PluginLocation) -> String {
    let repository = address(&location.repository).to_lowercase();
    match &location.path {
        Some(path) => format!("{repository}/{path}"),
        None => repository,
    }
}

/// `repository` as `host/owner/repo`, its case kept, however it is written: GitHub's
/// `owner/repo`, a URL, or an SSH address, each with or without `.git`.
pub(super) fn address(repository: &str) -> String {
    let repository = repository
        .split_once("://")
        .map_or(repository, |(_, rest)| rest);
    let repository = match repository.strip_prefix("git@") {
        Some(rest) => rest.replacen(':', "/", 1),
        // GitHub's `owner/repo` names no host.
        None if !repository
            .split('/')
            .next()
            .unwrap_or_default()
            .contains('.') =>
        {
            format!("github.com/{repository}")
        }
        None => repository.to_owned(),
    };
    repository
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::location_key;
    use skillbinder_proto::PluginLocation;

    #[test]
    fn a_repository_is_one_key_however_it_is_written() {
        let key = |repository: &str| {
            location_key(&PluginLocation {
                repository: repository.to_owned(),
                path: Some("plugins/expo".to_owned()),
                git_ref: None,
            })
        };
        let expected = "github.com/expo/skills/plugins/expo";
        for written in [
            "expo/skills",
            "https://github.com/expo/skills.git",
            "git@github.com:expo/skills.git",
            "https://GitHub.com/expo/skills/",
        ] {
            assert_eq!(key(written), expected, "{written}");
        }
    }
}
