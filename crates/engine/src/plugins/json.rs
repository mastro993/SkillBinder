//! Agents' records, read bounded. A missing file is `None`; one that can't be read or parsed is
//! an error whose cause names it, never an empty record (design T2).

use crate::storage;
use serde::de::DeserializeOwned;
use skillbinder_proto::{AppError, AppResult, ErrorCategory};
use std::{fs, io::Read, path::Path};

/// The largest record read; a marketplace's file lists hundreds of plugins.
const LIMIT: u64 = 16 * 1024 * 1024;

/// `path` parsed as `T`, or `None` when there is no such file.
pub(super) fn read<T: DeserializeOwned>(path: &Path) -> AppResult<Option<T>> {
    bytes(path)?.map(|bytes| parse(&bytes, path)).transpose()
}

/// `path` parsed as `T` once its `//` comment lines are dropped, as GitHub Copilot writes its
/// `config.json`.
pub(super) fn read_commented<T: DeserializeOwned>(path: &Path) -> AppResult<Option<T>> {
    let Some(bytes) = bytes(path)? else {
        return Ok(None);
    };
    let text = String::from_utf8_lossy(&bytes);
    let json: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    parse(json.join("\n").as_bytes(), path).map(Some)
}

/// `path`'s bytes, or `None` when there is no such file.
pub(super) fn bytes(path: &Path) -> AppResult<Option<Vec<u8>>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(storage::error_at("opening", path)(error)),
    };
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(storage::error_at("reading", path))?;
    if bytes.len() as u64 > LIMIT {
        return Err(unreadable().because(format_args!("{} is over 16 MiB", path.display())));
    }
    Ok(Some(bytes))
}

fn parse<T: DeserializeOwned>(bytes: &[u8], path: &Path) -> AppResult<T> {
    serde_json::from_slice(bytes)
        .map_err(|error| unreadable().because(format_args!("parsing {}: {error}", path.display())))
}

/// A record SkillBinder can't read.
pub(super) fn unreadable() -> AppError {
    AppError::new(
        ErrorCategory::Validation,
        "Its plugin records aren't in a format SkillBinder reads.",
        "Check the agent's plugins with its own command. See logs for details.",
    )
}
