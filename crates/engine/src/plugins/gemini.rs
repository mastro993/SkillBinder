//! Gemini CLI's row, confirmed against Gemini CLI 0.72.0's `--help` and a real install, update,
//! and uninstall. Its home is `GEMINI_CLI_HOME`, else the user's. Each extension is a folder of
//! `.gemini/extensions/` holding `gemini-extension.json`, its name, version, and description, and
//! `.gemini-extension-install.json`, where it came from: `source`, `type` (`git` and
//! `github-release` from a repository, `local` and `link` from a folder), and `ref`. It is Off at
//! user scope when the last of its `overrides` in `extension-enablement.json` that matches the
//! home folder disables it. `gemini extensions install <url>` takes a repository whose root holds
//! `gemini-extension.json`, with `--consent` because the install dialog asked instead (P11) and
//! `--skip-settings` because nothing could answer its questions; `uninstall` takes the
//! extension's name. No Update (A8): `update` asks its consent again whenever the extension's
//! files change, takes no `--consent`, and exits 0 when the closed input declines.

use super::{Installed, Records, json, manifest};
use crate::{logging::Logger, places::Places, storage};
use serde::Deserialize;
use skillbinder_proto::*;
use std::{collections::BTreeMap, fs, io::ErrorKind, path::Path};

/// An extension's manifest, which a folder must hold to be one.
const MANIFEST: &str = "gemini-extension.json";

#[derive(Deserialize)]
struct InstallMetadata {
    source: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "ref")]
    git_ref: Option<String>,
}

#[derive(Deserialize)]
struct Enablement {
    #[serde(default)]
    overrides: Vec<String>,
}

/// `gemini extensions install <url> --consent --skip-settings` and `uninstall <name>`; no Update.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    let arguments: &[&str] = match action {
        PluginAction::Install => &["install", key, "--consent", "--skip-settings"],
        PluginAction::Update => return None,
        PluginAction::Uninstall => &["uninstall", key],
    };
    let extensions = std::iter::once("extensions").chain(arguments.iter().copied());
    Some(extensions.map(str::to_owned).collect())
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let home = places
        .variable("GEMINI_CLI_HOME")
        .unwrap_or_else(|| places.home.clone());
    let extensions = home.join(".gemini/extensions");
    let mut folders: Vec<_> = match fs::read_dir(&extensions) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.join(MANIFEST).is_file())
            .collect(),
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(storage::error_at("listing", &extensions)(error)),
    };
    folders.sort();
    let enablement: BTreeMap<String, Enablement> =
        json::read(&extensions.join("extension-enablement.json"))?.unwrap_or_default();
    let mut installed = Vec::new();
    for root in folders {
        let about = manifest::about(&root, &[MANIFEST]);
        let Some(name) = about
            .name
            .or_else(|| Some(root.file_name()?.to_string_lossy().into_owned()))
        else {
            continue;
        };
        let metadata: Option<InstallMetadata> =
            json::read(&root.join(".gemini-extension-install.json"))?;
        let source = match metadata {
            Some(metadata) if matches!(metadata.kind.as_str(), "git" | "github-release") => {
                PluginSource::Git(PluginLocation {
                    repository: metadata.source,
                    path: None,
                    git_ref: metadata.git_ref,
                })
            }
            _ => PluginSource::Local,
        };
        let off = enablement
            .get(&name)
            .is_some_and(|rules| off(&rules.overrides, &home));
        installed.push(Installed {
            key: name.clone(),
            name,
            source,
            install: PluginInstall {
                agent: PluginAgent::GeminiCli,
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

/// Whether `rules` leave the extension off in `home`: each is a folder, `!` before it when it
/// disables and `*` after it when it covers the folders under it too, and the last that matches
/// wins.
fn off(rules: &[String], home: &Path) -> bool {
    let folder = |path: &str| format!("{}/", path.trim_end_matches('/'));
    let home = folder(&home.to_string_lossy());
    rules.iter().fold(false, |off, rule| {
        let disables = rule.starts_with('!');
        let rule = rule.trim_start_matches('!');
        let matches = match rule.strip_suffix('*') {
            Some(base) => home.starts_with(&folder(base)),
            None => home == folder(rule),
        };
        if matches { disables } else { off }
    })
}

#[cfg(test)]
mod tests {
    use super::off;
    use std::path::Path;

    #[test]
    fn the_last_rule_matching_home_says_whether_it_is_off() {
        let home = Path::new("/Users/ada");
        let rules = |rules: &[&str]| rules.iter().map(|r| (*r).to_owned()).collect::<Vec<_>>();
        assert!(off(&rules(&["!/Users/ada/*"]), home));
        assert!(!off(&rules(&["!/Users/ada/*", "/Users/ada/*"]), home));
        assert!(off(&rules(&["!/*"]), home));
        // A project's rule doesn't turn it off at user scope.
        assert!(!off(&rules(&["!/Users/ada/work/app/"]), home));
        assert!(!off(&[], home));
    }
}
