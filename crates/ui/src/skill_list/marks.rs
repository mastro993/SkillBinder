//! The marks after a skill's slug, in order: its update, with the reason the last one failed;
//! New; content changed outside SkillBinder; and its validation, with each finding. At a row's
//! end, a warning glyph counts its copies that are not applied and opens their review.

use crate::dialogs::copies_review::{self, open_skill};
use crate::state::State;
use rune::{Cursor, El};
use rune_kit::Kit;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{ALERT_CIRCLE, UPLOAD_CIRCLE};
use skillbinder_design::status_glyph::{Status, status_glyph};
use skillbinder_proto::{Skill, SkillId, ValidationMessage, ValidationStatus};

pub(super) fn marks(s: &State, skill: &Skill, k: &Kit) -> Vec<El> {
    let id = &skill.id;
    let update = update_mark(s, id, format!("update-{id}"), k);
    let new = skill.new.then(|| new_chip(id, k));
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
    let validation = details.and_then(|details| {
        let key = format!("validation-{id}");
        validation(key, details.validation, &details.messages, k)
    });
    [update, new, drift, validation]
        .into_iter()
        .flatten()
        .collect()
}

/// The mark of a library skill installed on this device and neither turned on nor opened since.
pub(crate) fn new_chip(id: &SkillId, k: &Kit) -> El {
    let label = ChipTone::Accent.label("New", k).key(format!("new-{id}"));
    chip(ChipTone::Accent, [label], k)
}

/// The glyph of a skill whose source has a newer version, keyed `key`, its tooltip saying why the
/// last update failed.
pub(crate) fn update_mark(s: &State, id: &SkillId, key: String, k: &Kit) -> Option<El> {
    let update = s.snapshot.updates.get(id)?;
    let tooltip = match &update.failure {
        Some(reason) => format!("Update available\nCouldn't update: {reason}"),
        None => "Update available".to_owned(),
    };
    let glyph = || status_glyph(key, Status::Info, &UPLOAD_CIRCLE, tooltip, k);
    update.available().then(glyph)
}

/// The validation glyph of a skill that passes with warnings, fails, or is blocked, its
/// tooltip listing each finding on its own line.
pub(crate) fn validation(
    key: String,
    validation: ValidationStatus,
    messages: &[ValidationMessage],
    k: &Kit,
) -> Option<El> {
    let (status, heading) = match validation {
        ValidationStatus::Valid => return None,
        ValidationStatus::Warning => (Status::Warning, "Passes validation with warnings"),
        ValidationStatus::Invalid => (Status::Danger, "Fails validation"),
        ValidationStatus::Blocked => (Status::Danger, "Blocked: this skill can't safely be copied"),
    };
    let tooltip = std::iter::once(heading)
        .chain(messages.iter().map(|found| found.message.as_str()))
        .collect::<Vec<_>>()
        .join("\n");
    Some(status_glyph(key, status, &ALERT_CIRCLE, tooltip, k))
}

/// The warning glyph of a skill with copies that are not applied, which opens their review.
pub(crate) fn unsettled(s: &State, id: &SkillId, k: &Kit) -> Option<El> {
    let tooltip = copies_review::unsettled(&s.snapshot, id)?;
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
