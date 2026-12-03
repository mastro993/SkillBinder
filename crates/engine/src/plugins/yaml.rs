//! Agents' YAML settings, read bounded as their JSON records are. A missing file is `None`; one
//! that can't be parsed is an error whose cause names it (design T2).

use super::json::{bytes, unreadable};
use skillbinder_proto::AppResult;
use std::path::Path;
use yaml_rust2::{Yaml, YamlLoader};

/// `path`'s first document, or `None` when there is no such file; an empty file is `Null`.
pub(super) fn read(path: &Path) -> AppResult<Option<Yaml>> {
    let Some(bytes) = bytes(path)? else {
        return Ok(None);
    };
    let text = String::from_utf8_lossy(&bytes);
    let documents = YamlLoader::load_from_str(&text).map_err(|error| {
        unreadable().because(format_args!("parsing {}: {error}", path.display()))
    })?;
    Ok(Some(documents.into_iter().next().unwrap_or(Yaml::Null)))
}

/// The strings of the list at `value[key]`, empty when there is none.
pub(super) fn strings<'a>(value: &'a Yaml, key: &str) -> Vec<&'a str> {
    value[key]
        .as_vec()
        .into_iter()
        .flatten()
        .filter_map(Yaml::as_str)
        .collect()
}
