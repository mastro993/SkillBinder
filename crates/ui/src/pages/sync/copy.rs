//! The Sync page's words the command shares: why a skill changed (Y5, Y8), a merge's choice in
//! History (Y6), and a count of skills.

use crate::pages::library::dates::from_unix;
use chrono::{DateTime, Datelike};
use skillbinder_proto::{ChangeKind, ChangedSkill, Reason};

/// Why a skill changed (Y8); unknown for a commit made before device names.
pub(crate) fn why(skill: &ChangedSkill) -> Option<String> {
    why_changed(skill.kind, skill.reason.as_ref())
}

/// Why a skill changed `kind`, from `reason`.
pub(crate) fn why_changed(kind: ChangeKind, reason: Option<&Reason>) -> Option<String> {
    Some(match reason? {
        Reason::Imported { from: Some(from) } => format!("Imported from {from}"),
        Reason::Imported { from: None } => "Imported".to_owned(),
        Reason::Installed => "Installed from Explore".to_owned(),
        Reason::Updated => "Updated from its source".to_owned(),
        Reason::Reinstalled => "Reinstalled".to_owned(),
        Reason::Restored { at } => format!(
            "Restored to the version of {}",
            version_day(*at, &chrono::Local::now())
        ),
        Reason::Record => "Record added".to_owned(),
        Reason::Outside if kind == ChangeKind::Removed => "Removed outside SkillBinder".to_owned(),
        Reason::Outside => "Changed outside SkillBinder".to_owned(),
    })
}

/// The day a restored version was made, in `now`'s time zone: "Nov 18", or "Nov 18, 2024" in
/// another year.
pub(crate) fn version_day<Tz: chrono::TimeZone>(at: u64, now: &DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let day = from_unix(at)
        .unwrap_or_default()
        .with_timezone(&now.timezone());
    if day.year() == now.year() {
        day.format("%b %-d").to_string()
    } else {
        day.format("%b %-d, %Y").to_string()
    }
}

/// A merge's choice in History (Y6): "Kept <device>'s <slug>".
pub(crate) fn kept(device: Option<&str>, slug: &str) -> String {
    match device {
        Some(device) => format!("Kept {device}'s {slug}"),
        None => format!("Kept the remote's {slug}"),
    }
}

/// "1 skill" or "<n> skills".
pub(crate) fn skills(count: usize) -> String {
    match count {
        1 => "1 skill".to_owned(),
        count => format!("{count} skills"),
    }
}

#[cfg(test)]
mod tests;
