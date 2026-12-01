//! What an installed plugin holds (design T3): its manifest's description, and its skills from
//! `skills/*/SKILL.md` and any `skills` paths the manifest names. Reads are bounded like the
//! scan's, so a huge plugin can't stall the read; a manifest that can't be read only loses its
//! description, since the plugin is still installed.

use super::PREVIEW_LIMIT;
use crate::payload;
use serde::Deserialize;
use skillbinder_proto::PluginSkill;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
};

/// The most skill folders looked at in one plugin.
const MAX_SKILLS: usize = 1000;
/// Manifests, in the order they are looked for.
const MANIFESTS: [&str; 2] = [".claude-plugin/plugin.json", "plugin.json"];

#[derive(Deserialize, Default)]
struct Manifest {
    description: Option<String>,
    #[serde(default)]
    skills: Paths,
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
}

pub(super) fn read(root: &Path) -> Contents {
    let manifest = MANIFESTS
        .iter()
        .find_map(|name| {
            let bytes = bounded(&root.join(name))?;
            serde_json::from_slice::<Manifest>(&bytes).ok()
        })
        .unwrap_or_default();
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
    }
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
