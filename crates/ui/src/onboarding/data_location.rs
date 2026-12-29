//! The step shown while application data is not writable (design F3): its path in the danger color
//! and Check again, with no Skip.

use super::still;
use super::view::{StepView, button};
use crate::short_work;
use crate::state::State;
use rune_kit::{ButtonVariant, Kit};
use skillbinder_design::notice::page_notice;
use skillbinder_design::status_glyph::Status;

pub(super) fn view(s: &State, k: &Kit) -> StepView {
    let path = &s.snapshot.bootstrap.data_path;
    let why = format!("{path} isn't writable.");
    StepView {
        title: "SkillBinder can't save its data",
        wide: false,
        body: vec![page_notice("data-location-note", Status::Danger, why, k)],
        leading: None,
        actions: vec![button(
            "Check again",
            "onboarding-check-again",
            ButtonVariant::Submit,
            still(s),
            check_again,
            k,
        )],
    }
}

/// Rechecks storage, and Git with it.
fn check_again(s: &mut State) {
    let client = s.svc.client.clone();
    short_work::run(s, async move { client.bootstrap().await }, |_, _| {});
}
