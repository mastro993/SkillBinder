use super::*;
use chrono::Utc;

const NOW: i64 = 1_800_000_000;

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(NOW, 0).unwrap_or_default()
}

#[test]
fn each_skill_says_why_it_changed() {
    let why_of = |kind, reason| {
        why(&ChangedSkill {
            slug: "review".to_owned(),
            kind,
            reason,
        })
    };
    let from = Some("Claude Code".to_owned());
    for (kind, reason, expected) in [
        (
            ChangeKind::Added,
            Some(Reason::Imported { from }),
            Some("Imported from Claude Code"),
        ),
        (
            ChangeKind::Added,
            Some(Reason::Imported { from: None }),
            Some("Imported"),
        ),
        (
            ChangeKind::Added,
            Some(Reason::Installed),
            Some("Installed from Explore"),
        ),
        (
            ChangeKind::Changed,
            Some(Reason::Updated),
            Some("Updated from its source"),
        ),
        (
            ChangeKind::Changed,
            Some(Reason::Reinstalled),
            Some("Reinstalled"),
        ),
        (
            ChangeKind::Changed,
            Some(Reason::Record),
            Some("Record added"),
        ),
        (
            ChangeKind::Changed,
            Some(Reason::Outside),
            Some("Changed outside SkillBinder"),
        ),
        (
            ChangeKind::Removed,
            Some(Reason::Outside),
            Some("Removed outside SkillBinder"),
        ),
        (ChangeKind::Removed, None, None),
    ] {
        assert_eq!(why_of(kind, reason).as_deref(), expected);
    }
    let today = chrono::Local::now();
    let restored = Reason::Restored {
        at: today.timestamp().unsigned_abs(),
    };
    assert_eq!(
        why_of(ChangeKind::Changed, Some(restored)),
        Some(format!(
            "Restored to the version of {}",
            today.format("%b %-d")
        ))
    );
}

#[test]
fn a_restored_version_names_its_day_with_the_year_only_when_it_differs() {
    let day = |at: i64| version_day(at.unsigned_abs(), &now());
    // 2027-01-15, the year of NOW, then a day of the year before.
    assert_eq!(day(NOW), "Jan 15");
    assert_eq!(day(NOW - 86_400 * 365), "Jan 15, 2026");
}

#[test]
fn a_merge_names_the_version_it_kept() {
    assert_eq!(kept(Some("Laptop"), "review"), "Kept Laptop's review");
    assert_eq!(kept(None, "review"), "Kept the remote's review");
}
