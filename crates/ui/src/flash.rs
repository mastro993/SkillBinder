//! Which part of a list flashes once, such as a skill brought back into it.

/// One flash of the row a skill's key names, or of the Ignored group's header for `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Flash {
    key: Option<String>,
    /// Numbers the flashes that followed one another, so each one plays from the start.
    count: u64,
}

impl Flash {
    /// The flash of `key` that takes the place of `last`.
    pub(crate) fn after(last: Option<&Self>, key: Option<String>) -> Self {
        let count = last.map_or(0, |last| last.count + 1);
        Self { key, count }
    }

    /// The flash's element key, new for each flash, when it flashes `key`.
    pub(crate) fn on(&self, key: Option<&str>) -> Option<String> {
        (self.key.as_deref() == key).then(|| format!("flash-{}", self.count))
    }
}

#[cfg(test)]
mod tests {
    use super::Flash;

    #[test]
    fn each_flash_plays_from_the_start_on_its_own_place() {
        let first = Flash::after(None, None);
        let second = Flash::after(Some(&first), Some("a".to_owned()));
        assert_eq!(first.on(None), Some("flash-0".to_owned()));
        assert_eq!(first.on(Some("a")), None);
        assert_eq!(second.on(Some("a")), Some("flash-1".to_owned()));
        assert_eq!(second.on(None), None);
    }
}
