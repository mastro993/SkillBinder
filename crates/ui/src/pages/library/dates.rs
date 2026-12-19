use chrono::{DateTime, Utc};

pub(crate) fn from_unix(seconds: u64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(i64::try_from(seconds).ok()?, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_times_are_unix_seconds() {
        assert_eq!(
            from_unix(1_791_979_200),
            DateTime::from_timestamp(1_791_979_200, 0)
        );
    }
}
