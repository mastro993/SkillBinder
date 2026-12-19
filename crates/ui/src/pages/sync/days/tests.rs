use super::*;
use chrono::FixedOffset;

/// One hour east of UTC, so a UTC evening can fall on the next local day.
fn zone() -> FixedOffset {
    FixedOffset::east_opt(3_600).unwrap_or_else(|| unreachable!())
}

/// A local time in [`zone`].
fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<FixedOffset> {
    zone()
        .with_ymd_and_hms(year, month, day, hour, minute, 0)
        .single()
        .unwrap_or_else(|| unreachable!())
}

/// Friday, November 27, 2026, at 10:00.
fn now() -> DateTime<FixedOffset> {
    at(2026, 11, 27, 10, 0)
}

fn change(when: DateTime<FixedOffset>) -> SyncChange {
    SyncChange {
        commit: "a".to_owned(),
        at: u64::try_from(when.timestamp()).unwrap_or_default(),
        device: None,
        skills: Vec::new(),
        choices: Vec::new(),
    }
}

#[test]
fn a_change_s_day_reads_today_yesterday_or_its_date() {
    let heading = |when| day(&change(when), &now());
    assert_eq!(heading(at(2026, 11, 27, 9, 15)), "Today");
    assert_eq!(heading(at(2026, 11, 27, 0, 0)), "Today");
    assert_eq!(heading(at(2026, 11, 26, 23, 59)), "Yesterday");
    assert_eq!(heading(at(2026, 11, 25, 18, 2)), "Wed, Nov 25");
    assert_eq!(heading(at(2026, 11, 12, 8, 0)), "Thu, Nov 12");
}

#[test]
fn days_and_times_follow_the_local_zone_across_midnight_and_years() {
    // 23:30 UTC on the 26th is already 00:30 on the 27th an hour east.
    let utc_evening = change(at(2026, 11, 27, 0, 30));
    assert_eq!(time(&utc_evening, &now()), "00:30");
    assert_eq!(day(&utc_evening, &now()), "Today");
    assert_eq!(
        day(&change(at(2025, 12, 31, 23, 0)), &now()),
        "Wed, Dec 31, 2025"
    );
    let january = at(2027, 1, 1, 8, 0);
    assert_eq!(day(&change(at(2026, 12, 31, 22, 0)), &january), "Yesterday");
}
