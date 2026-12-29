//! What the page says over the skill's file: how the last update went, until the page changes;
//! that its content changed outside SkillBinder; why its last check or update failed; and how
//! many of its copies need review.

use crate::dialogs::copies_review::{open_skill, unsettled};
use crate::skill_updates::summary;
use crate::snapshot_query::library_skill;
use crate::state::{State, WindowState};
use rune::{El, col, row, text};
use rune_kit::{Button, ControlSize, Kit};
use skillbinder_design::notice::page_notice;
use skillbinder_design::status_glyph::Status;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{Drift, SkillId, UpdateCheck};

/// The notes of skill `id`'s page, in order.
pub(super) fn view(s: &State, window: &WindowState, id: &SkillId, k: &Kit) -> Vec<El> {
    let outcome = window.update_outcome.as_ref().map(|outcome| {
        text(summary(outcome))
            .key("skill-update-outcome")
            .font(style::BODY_MD)
            .color(k.c.text_muted)
    });
    let drift = library_skill(&s.snapshot, id).and_then(|skill| skill.drift);
    let drift = drift.map(|drift| page_notice("drift-note", Status::Warning, changed(drift), k));
    [outcome, drift, update(s, id, k), copies(s, id, k)]
        .into_iter()
        .flatten()
        .collect()
}

/// Why a drifted skill's page warns, and what Reinstall would do.
fn changed(drift: Drift) -> &'static str {
    match drift {
        Drift::Restorable => {
            "Changed outside SkillBinder. Reinstall restores the content its record holds."
        }
        Drift::Lost => {
            "Changed outside SkillBinder. Neither the library's history nor the skill's source \
             holds its recorded content any more, so it can't be reinstalled."
        }
    }
}

/// Why the skill's last check or update failed, if either did.
fn update(s: &State, id: &SkillId, k: &Kit) -> Option<El> {
    let update = s.snapshot.updates.get(id)?;
    let line = |key: &'static str, line: String| {
        text(line)
            .key(key)
            .font(style::BODY_SM)
            .color(k.c.text_muted)
    };
    let check = match &update.check {
        UpdateCheck::Failed(reason) => Some(line("update-check-note", reason.clone())),
        UpdateCheck::UpToDate | UpdateCheck::Available => None,
    };
    let failure = update
        .failure
        .as_ref()
        .map(|reason| line("update-failure-note", format!("Couldn't update: {reason}")));
    let failed = check.is_some() || failure.is_some();
    failed.then(|| col().gap(space::XS).children(check).children(failure))
}

/// How many of the skill's copies are not applied, with Review to list them.
fn copies(s: &State, id: &SkillId, k: &Kit) -> Option<El> {
    let summary = unsettled(&s.snapshot, id)?;
    let skill = id.clone();
    let review = Button::new("Review")
        .control_size(ControlSize::Small)
        .aria_disabled(s.gate.blocked(&s.snapshot))
        .on_press(move |s: &mut State| open_skill(s, &skill))
        .build(k)
        .key("copies-review");
    let note = page_notice("copies-note", Status::Warning, summary, k);
    Some(
        row()
            .gap(space::MD)
            .items_center()
            .child(note)
            .child(review),
    )
}
