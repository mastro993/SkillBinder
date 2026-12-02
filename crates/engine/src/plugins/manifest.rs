//! What an installed plugin holds (design T3): its manifest's description, its skills from
//! `skills/*/SKILL.md` and any `skills` paths the manifest names, and the hook commands and MCP
//! servers an install's consent names (P11), from the manifest's `hooks` and `mcpServers`, else
//! `hooks/hooks.json` and `.mcp.json`. Reads are bounded like the scan's, so a huge plugin can't
//! stall the read; a manifest that can't be read only loses what it says, since the plugin is
//! still installed.

use super::PREVIEW_LIMIT;
use crate::payload;
use serde::Deserialize;
use serde_json::Value;
use skillbinder_proto::PluginSkill;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

/// The most skill folders looked at in one plugin.
const MAX_SKILLS: usize = 1000;
/// Manifests, in the order they are looked for (design T3); Droid's converted copy keeps
/// `.factory-plugin/plugin.json` in place of `.claude-plugin/plugin.json`.
const MANIFESTS: [&str; 3] = [
    ".claude-plugin/plugin.json",
    "plugin.json",
    ".factory-plugin/plugin.json",
];

#[derive(Deserialize, Default)]
struct Manifest {
    description: Option<String>,
    #[serde(default)]
    skills: Paths,
    hooks: Option<Value>,
    #[serde(rename = "mcpServers")]
    mcp_servers: Option<Value>,
}

/// A manifest's `skills`: one path or several.
#[derive(Deserialize)]
#[serde(untagged)]
enum Paths {
    One(String),
    Many(Vec<String>),
}

impl Default for Paths {
    fn default() -> Self {
        Self::Many(Vec::new())
    }
}

/// What a plugin's folder holds.
#[derive(Debug, Default)]
pub(super) struct Contents {
    pub description: Option<String>,
    /// Each skill, by slug, with its folder.
    pub skills: BTreeMap<String, (PluginSkill, PathBuf)>,
    pub hooks: usize,
    pub mcp_servers: usize,
}

pub(super) fn read(root: &Path) -> Contents {
    let manifest = MANIFESTS
        .iter()
        .find_map(|name| {
            let bytes = bounded(&root.join(name))?;
            serde_json::from_slice::<Manifest>(&bytes).ok()
        })
        .unwrap_or_default();
    let hooks = counted(
        root,
        manifest.hooks.as_ref(),
        "hooks/hooks.json",
        hook_commands,
    );
    let mcp_servers = counted(root, manifest.mcp_servers.as_ref(), ".mcp.json", servers);
    let named = match manifest.skills {
        Paths::One(path) => vec![path],
        Paths::Many(paths) => paths,
    };
    let mut skills = BTreeMap::new();
    let mut looked = 0;
    for folder in ["skills".to_owned()].into_iter().chain(named) {
        let Some(folder) = inside(root, &folder) else {
            continue;
        };
        // A path names one skill's folder or a folder of skills.
        let candidates = if folder.join("SKILL.md").is_file() {
            vec![folder]
        } else {
            children(&folder)
        };
        for candidate in candidates {
            looked += 1;
            if looked > MAX_SKILLS {
                break;
            }
            if let Some((slug, skill)) = skill(&candidate) {
                skills.entry(slug).or_insert((skill, candidate));
            }
        }
    }
    Contents {
        description: manifest.description.filter(|text| !text.trim().is_empty()),
        skills,
        hooks,
        mcp_servers,
    }
}

/// What a plugin's own files say of it, for a row whose agent records only where it came from.
#[derive(Debug, Default)]
pub(super) struct About {
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
}

/// Each of name, version, and description as the first of `files` under `root` to give it says;
/// a file that can't be read says nothing, since the plugin is still installed.
pub(super) fn about(root: &Path, files: &[&str]) -> About {
    let mut about = About::default();
    for file in files {
        let Some(value) = bounded(&root.join(file))
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        else {
            continue;
        };
        let text = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        about.name = about.name.or_else(|| text("name"));
        about.version = about.version.or_else(|| text("version"));
        about.description = about.description.or_else(|| text("description"));
    }
    about
}

/// What `declared` counts: a configuration inline, a file of one under `root`, or a list of
/// either; when the manifest declares nothing, the `default` file's.
fn counted(
    root: &Path,
    declared: Option<&Value>,
    default: &str,
    count: fn(&Value) -> usize,
) -> usize {
    let file = |relative: &str| {
        inside(root, relative)
            .and_then(|path| bounded(&path))
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .map_or(0, |config| count(&config))
    };
    match declared {
        None => file(default),
        Some(Value::String(relative)) => file(relative),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| counted(root, Some(item), default, count))
            .sum(),
        Some(config) => count(config),
    }
}

/// The commands of a hooks configuration, `{"hooks": {event: [{matcher, hooks: [..]}]}}`.
fn hook_commands(config: &Value) -> usize {
    let events = config.get("hooks").unwrap_or(config);
    events
        .as_object()
        .into_iter()
        .flat_map(|events| events.values())
        .filter_map(Value::as_array)
        .flatten()
        .map(|matcher| {
            matcher
                .get("hooks")
                .and_then(Value::as_array)
                .map_or(1, Vec::len)
        })
        .sum()
}

/// The servers of an MCP configuration, `{"mcpServers": {name: ..}}` or the servers alone.
fn servers(config: &Value) -> usize {
    config
        .get("mcpServers")
        .unwrap_or(config)
        .as_object()
        .map_or(0, |servers| servers.len())
}

/// `relative` under `root`, unless it climbs out of it.
fn inside(root: &Path, relative: &str) -> Option<PathBuf> {
    let path = Path::new(relative);
    path.components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
        .then(|| root.join(path))
}

fn children(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut children: Vec<PathBuf> = entries
        .flatten()
        .take(MAX_SKILLS + 1)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    children.sort();
    children
}

/// The skill in `folder`, when it holds a SKILL.md.
fn skill(folder: &Path) -> Option<(String, PluginSkill)> {
    let slug = folder.file_name()?.to_str()?.to_owned();
    let skill_md = folder.join("SKILL.md");
    if !skill_md.is_file() {
        return None;
    }
    let description = bounded(&skill_md)
        .and_then(|bytes| payload::name_and_description(&bytes))
        .and_then(|(_, description)| description)
        .unwrap_or_default();
    let skill = PluginSkill {
        key: crate::library::normalized(&slug),
        slug: slug.clone(),
        description,
    };
    Some((slug, skill))
}

/// `path`'s bytes, unless it is missing, unreadable, or over the preview limit.
fn bounded(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(PREVIEW_LIMIT + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= PREVIEW_LIMIT).then_some(bytes)
}
