//! The marks after a skill's slug, in order: its update, with the reason the last one failed;
//! New; content changed outside SkillBinder; and its validation, with each finding. At a row's
//! end, a warning glyph counts its copies that are not applied and opens their review.

use crate::dialogs::copies_review::{library_copies, open_skill};
use crate::state::State;
use rune::{Cursor, El};
use rune_kit::Kit;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{ALERT_CIRCLE, UPLOAD_CIRCLE};
use skillbinder_design::status_glyph::{Status, status_glyph};
use skillbinder_proto::{CopyState, Skill, SkillDetails, SkillId, ValidationStatus};

pub(super) fn marks(s: &State, skill: &Skill, k: &Kit) -> Vec<El> {
    let id = &skill.id;
    let update = s
        .snapshot
        .updates
        .get(id)
        .filter(|update| update.available())
        .map(|update| {
            let tooltip = match &update.failure {
                Some(reason) => format!("Update available\nCouldn't update: {reason}"),
                None => "Update available".to_owned(),
            };
            status_glyph(
                format!("update-{id}"),
                Status::Info,
                &UPLOAD_CIRCLE,
                tooltip,
                k,
            )
        });
    let new = skill.new.then(|| {
        let label = ChipTone::Accent.label("New", k).key(format!("new-{id}"));
        chip(ChipTone::Accent, [label], k)
    });
    let drift = skill.drift.map(|_| {
        status_glyph(
            format!("drift-{id}"),
            Status::Warning,
            &ALERT_CIRCLE,
            "Changed outside SkillBinder",
            k,
        )
    });
    let details = s.snapshot.library.as_ref().and_then(|l| l.details.get(id));
    let validation = details.and_then(|details| validation(id, details, k));
    [update, new, drift, validation]
        .into_iter()
        .flatten()
        .collect()
}

/// The validation glyph of a skill that passes with warnings, fails, or is blocked, its
/// tooltip listing each finding on its own line.
fn validation(id: &SkillId, details: &SkillDetails, k: &Kit) -> Option<El> {
    let (status, heading) = match details.validation {
        ValidationStatus::Valid => return None,
        ValidationStatus::Warning => (Status::Warning, "Passes validation with warnings"),
        ValidationStatus::Invalid => (Status::Danger, "Fails validation"),
        ValidationStatus::Blocked => (Status::Danger, "Blocked: this skill can't safely be copied"),
    };
    let tooltip = std::iter::once(heading)
        .chain(details.messages.iter().map(|found| found.message.as_str()))
        .collect::<Vec<_>>()
        .join("\n");
    let key = format!("validation-{id}");
    Some(status_glyph(key, status, &ALERT_CIRCLE, tooltip, k))
}

/// The warning glyph of a skill with copies that are not applied, which opens their review.
pub(super) fn unsettled(s: &State, id: &SkillId, k: &Kit) -> Option<El> {
    let copies = library_copies(&s.snapshot);
    let count = copies
        .iter()
        .filter(|copy| &copy.skill == id && copy.state != CopyState::Applied)
        .count();
    let tooltip = match count {
        0 => return None,
        1 => "1 copy needs review".to_owned(),
        count => format!("{count} copies need review"),
    };
    let skill = id.clone();
    let glyph = status_glyph(
        format!("unsettled-{id}"),
        Status::Warning,
        &ALERT_CIRCLE,
        tooltip,
        k,
    )
    .role("button")
    .focusable(true)
    .press_on_return()
    .cursor(Cursor::Pointer)
    .on_press(move |s: &mut State| open_skill(s, &skill));
    Some(glyph)
}
