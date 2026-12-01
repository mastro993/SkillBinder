//! Agents' JSON records, read bounded. A missing file is `None`; one that can't be read or parsed
//! is an error whose cause names it, never an empty record (design T2).

use crate::storage;
use serde::de::DeserializeOwned;
use skillbinder_proto::{AppError, AppResult, ErrorCategory};
use std::{fs, io::Read, path::Path};

/// The largest record read; a marketplace's file lists hundreds of plugins.
const LIMIT: u64 = 16 * 1024 * 1024;

/// `path` parsed as `T`, or `None` when there is no such file.
pub(super) fn read<T: DeserializeOwned>(path: &Path) -> AppResult<Option<T>> {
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
    serde_json::from_slice(&bytes)
        .map(Some)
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
