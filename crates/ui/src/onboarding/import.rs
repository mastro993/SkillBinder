//! Onboarding's last step (design O1, O2, O4, O5, O7, I12): once the library exists, it scans
//! your agents and sums up what it found, leaving ignored skills out; Review list opens the Import
//! skills dialog over the step's own list, ending with Done. Import applies the ticked skills into
//! the Default preset under the progress strip and finishes onboarding into Library; Skip, or
//! Continue when every found skill is ignored, finishes it importing nothing.

mod summary;
#[cfg(test)]
mod tests;

use super::still;
use super::view::{StepView, button, lead};
use crate::activity::{Activity, Landing};
use crate::dialogs::ImportSkills;
use crate::dialogs::import_skills::{
    Phase, changed_line, prepare, prepare_changed, review_first, start_first, ticked,
};
use crate::pages::import::list::import_label;
use crate::state::State;
use crate::{short_work, strip};
use rune::{El, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::icons::ARROW_RIGHT;
use skillbinder_design::notice::{page_notice, working_notice};
use skillbinder_design::status_glyph::Status;
use skillbinder_proto::{AppResult, ErrorCategory, FoundImport};
use summary::{Summary, card};

const LEAD: &str = "Importing copies these skills from your agents into your library, each \
                    staying active for the agents that have it. You can import others later with \
                    Scan for skills in Library.";
const NOTHING: &str = "No skills to import were found in your agents.";
const LINE: &str = "onboarding-import-line";
/// Review list, which opens the dialog and takes the focus back.
const REVIEW: &str = "onboarding-review";

/// Starts the step's scan the first time the step shows.
pub(super) fn start(s: &mut State) {
    start_first(s, REVIEW);
}

/// The step: Scanning…, the reason a scan failed, nothing found, or the lead with the summary and
/// Review list, then the buttons (O1 to O5).
pub(super) fn view(s: &State, k: &Kit) -> StepView {
    let window = s.window.as_ref();
    let list = window.and_then(|window| window.onboarding.import.as_deref());
    let still = still(s);
    let finishes = |label: &str, key: &str, variant| button(label, key, variant, still, finish, k);
    let skip = || finishes("Skip", "onboarding-skip", ButtonVariant::Neutral);
    let next = || finishes("Continue", "onboarding-next", ButtonVariant::Submit);
    let (body, actions) = match list.map(|list| (list, list.phase())) {
        None | Some((_, Phase::Scanning)) => (
            vec![lead(LEAD, k), working_notice(LINE, "Scanning…", k)],
            vec![skip(), import_button(import_label(0), false, true, k)],
        ),
        Some((_, Phase::Failed(reason))) => {
            let why = format!("Couldn't scan: {reason}");
            let submit = ButtonVariant::Submit;
            (
                vec![page_notice(LINE, Status::Danger, why, k)],
                vec![
                    skip(),
                    button("Retry", "onboarding-retry", submit, still, prepare, k),
                ],
            )
        }
        Some((_, Phase::Empty)) => (vec![lead(NOTHING, k)], vec![next()]),
        Some((list, Phase::Ready(found))) => {
            let summary = Summary::of(&found.scan, &s.snapshot);
            // With every found skill ignored, Continue finishes importing nothing (I12).
            let import = match summary.offers() {
                true => {
                    let (chosen, ready) = list.offer(found, &s.snapshot);
                    let label = import_label(chosen.ids.len());
                    import_button(label, list.refreshing(), still || !ready, k)
                }
                false => next(),
            };
            (found_skills(s, list, found, still, k), vec![skip(), import])
        }
    };
    StepView {
        title: "Import your skills",
        wide: false,
        body,
        leading: None,
        actions,
    }
}

/// The lead, the summary card, and Review list, which opens the Import skills dialog over the
/// step's own list (O7), then the line saying the list changed, if it did.
fn found_skills(
    s: &State,
    list: &ImportSkills,
    found: &FoundImport,
    still: bool,
    k: &Kit,
) -> Vec<El> {
    let muted = k.c.text_muted;
    let review = Button::new("Review list")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .icon(&ARROW_RIGHT)
        .label_with(move |font, _| text("Review list").font(font).color(muted))
        .aria_disabled(still)
        .on_press(review_first)
        .build(k)
        .key(REVIEW);
    let shown = [
        lead(LEAD, k),
        card(&found.scan, &s.snapshot, k),
        row().child(review),
    ];
    let changed = list.changed().then(|| changed_line(k));
    shown.into_iter().chain(changed).collect()
}

/// The primary "Import N skills", which spins while its list is prepared again.
fn import_button(label: String, refreshing: bool, inactive: bool, k: &Kit) -> El {
    let variant = match refreshing {
        true => ButtonVariant::Loading,
        false => ButtonVariant::Submit,
    };
    button(&label, "onboarding-import", variant, inactive, import, k)
}

/// Skip or Continue: finishes onboarding into Library, importing nothing.
fn finish(s: &mut State) {
    let client = s.svc.client.clone();
    let finishing = async move { client.finish_onboarding(None).await };
    short_work::run(s, finishing, |_, _| {});
}

/// Imports the ticked skills into Default under the progress strip, finishing onboarding into
/// Library.
fn import(s: &mut State) {
    let Some(import) = ticked(s) else {
        return;
    };
    let skills = import.skills.len();
    let client = s.svc.client.clone();
    let importing = async move {
        client.finish_onboarding(Some(import)).await?;
        Ok(Landing { imported: skills })
    };
    strip::block(s, Activity::Importing { skills }, importing, imported);
}

/// The import returned: one refused because the list changed prepares it again, in place of the
/// error (D11).
fn imported(s: &mut State, result: AppResult<Landing>) {
    let Err(error) = result else {
        return;
    };
    if error.category != ErrorCategory::Stale {
        return;
    }
    if let Some(window) = &mut s.window {
        window.error = None;
    }
    prepare_changed(s);
}
