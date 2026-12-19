//! History's words (Y6): how many changes a page holds, and the day and time a change was made,
//! its day as "Today", "Yesterday", or a date.

use crate::pages::library::dates::from_unix;
use chrono::{DateTime, Datelike, TimeZone};
use skillbinder_proto::SyncChange;
use std::fmt::Display;

/// How many changes a page holds (A3).
pub(crate) const PAGE: usize = 50;

/// "Today", "Yesterday", "Wed, Nov 12", or, in another year, "Tue, Nov 12, 2024".
fn heading(date: chrono::NaiveDate, today: chrono::NaiveDate) -> String {
    if date == today {
        "Today".to_owned()
    } else if today.pred_opt() == Some(date) {
        "Yesterday".to_owned()
    } else if date.year() == today.year() {
        date.format("%a, %b %-d").to_string()
    } else {
        date.format("%a, %b %-d, %Y").to_string()
    }
}

/// The day `change` was made, as its heading reads it.
pub(crate) fn day<Tz: TimeZone>(change: &SyncChange, now: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    heading(local(change, now).date_naive(), now.date_naive())
}

/// When `change` was made, as "09:15" in `now`'s time zone.
pub(crate) fn time<Tz: TimeZone>(change: &SyncChange, now: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    local(change, now).format("%H:%M").to_string()
}

fn local<Tz: TimeZone>(change: &SyncChange, now: &DateTime<Tz>) -> DateTime<Tz> {
    from_unix(change.at)
        .unwrap_or_default()
        .with_timezone(&now.timezone())
}

#[cfg(test)]
mod tests;
