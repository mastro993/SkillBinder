//! A Claude-format marketplace's listing, `.claude-plugin/marketplace.json` in its clone, which
//! says where each of its plugins lives (design T4). An entry gives the plugin's location as a
//! folder of the marketplace's repository (`./plugins/x`), another repository's root (`url`,
//! `github`), or a folder of another repository (`git-subdir`); a shape not listed here leaves
//! the location unknown. A listing is its maintainer's file, not the agent's record of what is
//! installed, so one that can't be read is logged and leaves its plugins' locations unknown:
//! every installed plugin still lists.

use super::json;
use crate::logging::{Area, Level, Logger};
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::*;
use std::path::Path;

#[derive(Deserialize)]
struct Listing {
    #[serde(default)]
    plugins: Vec<Entry>,
}

/// One plugin a marketplace lists.
#[derive(Deserialize)]
pub(super) struct Entry {
    pub name: String,
    pub description: Option<String>,
    source: Option<Value>,
}

impl Entry {
    /// Where the plugin lives, `repository` being its marketplace's.
    pub fn location(&self, repository: Option<&str>) -> Option<PluginLocation> {
        location(self.source.as_ref()?, repository)
    }
}

/// The entries of the marketplace cloned at `clone`; none when it has no listing, or `agent`'s
/// clone of it can't be read, which is logged.
pub(super) fn read(clone: &Path, agent: PluginAgent, log: &Logger) -> Vec<Entry> {
    match json::read::<Listing>(&clone.join(".claude-plugin/marketplace.json")) {
        Ok(listing) => listing.map(|listing| listing.plugins).unwrap_or_default(),
        Err(error) => {
            log.event(Level::Warn, Area::Plugins, "marketplace unreadable")
                .field("agent", agent.id())
                .error(&error);
            Vec::new()
        }
    }
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// A repository as a Claude-format record gives it: GitHub's `owner/repo`, or a Git URL; a
/// folder has none.
pub(super) fn repository(source: &Value) -> Option<String> {
    match text(source, "source")? {
        "github" => text(source, "repo"),
        "git" | "url" => text(source, "url"),
        _ => None,
    }
    .map(str::to_owned)
}

/// Where a `source` record's plugin lives, `repository` being its marketplace's: a folder of it,
/// or a repository's root or folder.
pub(super) fn location(source: &Value, repository: Option<&str>) -> Option<PluginLocation> {
    if let Some(folder) = source.as_str() {
        return Some(PluginLocation {
            repository: repository?.to_owned(),
            path: folder_path(folder),
            git_ref: None,
        });
    }
    let (repository, path) = match text(source, "source")? {
        "github" => (text(source, "repo")?, None),
        "url" | "git" => (text(source, "url")?, None),
        "git-subdir" => (
            text(source, "url")?,
            text(source, "path").and_then(folder_path),
        ),
        _ => return None,
    };
    Some(PluginLocation {
        repository: repository.to_owned(),
        path,
        git_ref: text(source, "ref").map(str::to_owned),
    })
}

/// A folder as an entry writes it, `./plugins/x/`, as `plugins/x`; the root is `None`.
fn folder_path(folder: &str) -> Option<String> {
    let parts: Vec<&str> = folder
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}
