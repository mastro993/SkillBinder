//! The home and environment the agents' folders are under, which Connect and the plugin readers
//! share.

use std::{collections::BTreeMap, path::PathBuf};

/// The home and environment the agents' folders are under.
#[derive(Clone, Debug)]
pub(crate) struct Places {
    pub home: PathBuf,
    pub environment: BTreeMap<String, String>,
}

impl Places {
    /// The environment variable `name`, unless empty. Windows ignores case, and names `PATH`
    /// `Path`.
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.environment
            .iter()
            .find(|(key, _)| {
                if cfg!(windows) {
                    key.eq_ignore_ascii_case(name)
                } else {
                    *key == name
                }
            })
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.is_empty())
    }

    /// The folder the environment variable `name` names, unless empty.
    pub(crate) fn variable(&self, name: &str) -> Option<PathBuf> {
        self.get(name).map(PathBuf::from)
    }

    /// The folder the environment variable `name` names, unless empty, a leading `~` meaning
    /// home.
    pub(crate) fn home_variable(&self, name: &str) -> Option<PathBuf> {
        let dir = self.get(name)?;
        Some(match dir.strip_prefix("~/") {
            Some(rest) => self.home.join(rest),
            None if dir == "~" => self.home.clone(),
            None => PathBuf::from(dir),
        })
    }
}
