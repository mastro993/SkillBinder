//! Pi's row, confirmed against Pi 1.7.0's `--help` and a real install. Its folder is
//! `PI_CODING_AGENT_DIR`, else `~/.pi/agent`. `packages` in its `settings.json` lists each
//! user-scope install as its source, as `pi install` took it, alone or as an object's `source`
//! (the object filters the package's resources): `npm:<package>[@<version>]`, a Git repository
//! (`git:<host>/<path>[@<ref>]`, or an HTTPS or SSH URL), or a local path. Pi checks a repository
//! out in `git/<host>/<path>/` and installs a package in `npm/node_modules/<name>/`; a package's
//! name, version, and description are its plugin manifest's or Gemini extension manifest's,
//! else its `package.json`'s, so a plugin Pi installed matches its other agents' installs. `pi
//! install|update|remove` take the source as written; an update never moves a versioned npm spec
//! or a Git ref. Pi turns resources off, never a whole package, so a package is never Off.

use super::{Installed, Records, json, manifest, merge::address};
use crate::{logging::Logger, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;
use std::path::{Path, PathBuf};

/// The files that name a package, in the order they are trusted.
const ABOUT: [&str; 4] = [
    ".claude-plugin/plugin.json",
    "plugin.json",
    "gemini-extension.json",
    "package.json",
];

#[derive(Deserialize, Default)]
struct Settings {
    #[serde(default)]
    packages: Vec<Package>,
}

/// A `packages` entry: its source, alone or with filters.
#[derive(Deserialize)]
#[serde(untagged)]
enum Package {
    Source(String),
    Filtered { source: String },
}

/// `pi install|update|remove <source>`.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let verb = match action {
        PluginAction::Install => "install",
        PluginAction::Update => "update",
        PluginAction::Uninstall => "remove",
    };
    Some([verb, key].map(str::to_owned).into())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let folder = places
        .variable("PI_CODING_AGENT_DIR")
        .unwrap_or_else(|| places.home.join(".pi/agent"));
    let settings: Settings = json::read(&folder.join("settings.json"))?.unwrap_or_default();
    let installed = settings
        .packages
        .into_iter()
        .map(|package| match package {
            Package::Source(source) | Package::Filtered { source } => {
                installed(places, &folder, source)
            }
        })
        .collect();
    Ok(Records {
        installed,
        marketplaces: Default::default(),
    })
}

/// The install `source` names, its files under Pi's `folder`.
fn installed(places: &Places, folder: &Path, source: String) -> Installed {
    let (plugin, root, fallback) = if let Some(spec) = source.strip_prefix("npm:") {
        let package = npm_name(spec.trim()).to_owned();
        let root = folder.join("npm/node_modules").join(&package);
        (PluginSource::Npm(package.clone()), root, package)
    } else if let Some(location) = git(&source) {
        let root = folder.join("git").join(&location.repository);
        let name = last_part(&location.repository);
        (PluginSource::Git(location), root, name)
    } else {
        let root = local(places, folder, &source);
        (PluginSource::Local, root, last_part(&source))
    };
    let about = manifest::about(&root, &ABOUT);
    Installed {
        name: about.name.unwrap_or(fallback),
        key: source,
        source: plugin,
        install: PluginInstall {
            agent: PluginAgent::Pi,
            version: about.version,
            off: false,
        },
        root,
        listed_description: about.description,
    }
}

/// An npm spec's package, without its version: `@scope/name@1.0.0` is `@scope/name`.
pub(super) fn npm_name(spec: &str) -> &str {
    let at = match spec.strip_prefix('@') {
        Some(scoped) => scoped.find('@').map(|index| index + 1),
        None => spec.find('@'),
    };
    at.map_or(spec, |index| &spec[..index])
}

/// A Git source's location, its repository as `host/path`: `git:` and any other form, or a URL.
fn git(source: &str) -> Option<PluginLocation> {
    let (spec, prefixed) = match source.strip_prefix("git:") {
        Some(spec) => (spec, true),
        None => (source, false),
    };
    if !prefixed && !spec.contains("://") && !spec.starts_with("git@") {
        return None;
    }
    // A ref follows the repository's last part, so an SSH address's `git@` is not one.
    let (repository, git_ref) = match spec.rsplit_once('/') {
        Some((head, last)) => match last.split_once('@') {
            Some((last, git_ref)) => (format!("{head}/{last}"), Some(git_ref.to_owned())),
            None => (spec.to_owned(), None),
        },
        None => (spec.to_owned(), None),
    };
    Some(PluginLocation {
        repository: address(&repository),
        path: None,
        git_ref,
    })
}

/// A local source's folder: `~` is home, and a relative path is under Pi's folder.
fn local(places: &Places, folder: &Path, source: &str) -> PathBuf {
    match source.strip_prefix("~/") {
        Some(rest) => places.home.join(rest),
        None => folder.join(source),
    }
}

fn last_part(path: &str) -> String {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(path)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_name_their_repository_or_package() {
        let repository = |source: &str| git(source).map(|l| (l.repository, l.git_ref));
        let fstack = Some(("github.com/mastro993/fstack".to_owned(), None));
        assert_eq!(repository("git:github.com/mastro993/fstack"), fstack);
        assert_eq!(repository("https://github.com/mastro993/fstack"), fstack);
        assert_eq!(
            repository("git:https://github.com/mastro993/fstack.git"),
            fstack
        );
        assert_eq!(repository("git:git@github.com:mastro993/fstack"), fstack);
        assert_eq!(
            repository("git:github.com/mastro993/fstack@v1.2.0"),
            Some((
                "github.com/mastro993/fstack".to_owned(),
                Some("v1.2.0".into())
            ))
        );
        assert_eq!(repository("./local/path"), None);
        assert_eq!(repository("npm:pi-subagents"), None);
        assert_eq!(npm_name("pi-subagents@0.88.0"), "pi-subagents");
        assert_eq!(npm_name("@scope/tools@1.0.0"), "@scope/tools");
        assert_eq!(npm_name("@scope/tools"), "@scope/tools");
    }
}
