//! The blocking progress strip (ADR 0007). A change that can write many copies blocks the app from
//! the click: a layer over the window takes every pointer event and key, and after 300 ms the
//! window takes a wash of the page color and a pill at its top shows how far the change has got.
//! Once shown, the strip stays at least 500 ms. It ends in a toast when no copy waits for the user,
//! or in `Done · N need attention` with Review and Close, N counting every copy that waits,
//! whichever change left it. The pill ends once the user closes it or no copy waits any more.
//!
//! Its times run on the window's clock, which each frame's poll reads: the strip takes its start
//! from the first frame after the change started, and its end from the first after it returned.

mod flow;
#[cfg(test)]
mod tests;
mod view;

pub(crate) use flow::{adopt, block, close, review_copies, tick};
pub(crate) use view::view;

use crate::activity::{Activity, Landing};
use crate::dialogs::copies_review::{Review, attention_label};
use skillbinder_proto::{ActivationProgress, ActivationStep, ManagedCopy};
use std::time::Duration;

/// How long a change runs before the strip shows.
const REVEAL_AFTER: Duration = Duration::from_millis(300);
/// How long a shown strip stays at least.
const SHOWN_AT_LEAST: Duration = Duration::from_millis(500);

/// The Done pill's label for `waiting` copies.
fn done_label(waiting: usize) -> String {
    format!("Done · {}", attention_label(waiting))
}

/// How far the strip has got.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Stage {
    Working,
    /// The change landed and the strip holds at 100% until it has shown long enough.
    Landed(Landing),
    /// The change was refused; the strip holds until it has shown long enough.
    Failed,
    /// The change landed with this many copies waiting for the user.
    Done(usize),
}

/// When the wash and the pill show.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reveal {
    /// Once the change has run for [`REVEAL_AFTER`].
    After,
    /// At the next frame, as for a window opened while the change runs.
    AtOnce,
    /// They show, since this time.
    At(f64),
}

/// What the strip draws.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Shown {
    /// Only the layer that blocks input.
    Blocker,
    /// The wash and the running pill at this percent.
    Working(u8),
    /// The wash and the Done pill for this many waiting copies.
    Done(usize),
}

/// How the strip ends once its time is up.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Finish {
    /// It closes and this toast confirms the change.
    Toast(String),
    /// It closes without a toast: the change was refused.
    Closed,
    /// It stays, as the Done pill.
    Done,
    /// The Done pill ends, as Close does: no copy waits any more, so it has nothing to report.
    Resolved,
}

/// What a frame does with the strip.
#[derive(Clone, Debug, PartialEq)]
enum Tick {
    /// It stays, and the next frame it needs comes at this time, if any.
    Stays(Option<f64>),
    /// Its time is up, and it ends so.
    Ends(Finish),
}

/// The strip while a blocking change runs and until its Done pill ends: closed by the user, or
/// by itself once no copy waits.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Strip {
    activity: Activity,
    /// When the change started, from the first frame after it did.
    started: Option<f64>,
    reveal: Reveal,
    /// The highest percent shown so far.
    percent: u8,
    /// The latest step the change reported, for the tooltip.
    step: Option<ActivationStep>,
    stage: Stage,
    /// When the change returned, from the first frame after it did.
    returned: Option<f64>,
    /// What the last frame drew, so a frame that draws something else asks for its motion.
    drawn: Shown,
}

impl Strip {
    fn new(activity: Activity, reveal: Reveal) -> Self {
        Self {
            activity,
            started: None,
            reveal,
            percent: 0,
            step: None,
            stage: Stage::Working,
            drawn: Shown::Blocker,
            returned: None,
        }
    }

    /// Whether the change has neither landed nor been refused yet.
    fn working(&self) -> bool {
        self.stage == Stage::Working
    }

    /// Follows the published progress. The percent never goes down, and a refresh that publishes
    /// no progress while the change runs keeps the last one.
    fn follow(&mut self, reported: Option<&ActivationProgress>) {
        if !self.working() {
            return;
        }
        if let Some(reported) = reported {
            self.percent = self.percent.max(reported.percent());
            if reported.step.is_some() {
                self.step.clone_from(&reported.step);
            }
        }
    }

    /// The change landed: the strip holds at 100% until it ends.
    fn land(&mut self, landing: Landing) {
        self.stage = Stage::Landed(landing);
        self.percent = 100;
    }

    /// The change was refused.
    fn fail(&mut self) {
        self.stage = Stage::Failed;
    }

    /// Follows the library's `copies` while the Done pill shows, so it counts the copies Review
    /// would list now. Once none waits, it keeps its count for the frame that ends the pill.
    fn recount(&mut self, copies: &[ManagedCopy]) {
        if let Stage::Done(shown) = &mut self.stage {
            match Review::of(copies).len() {
                0 => {}
                waiting => *shown = waiting,
            }
        }
    }

    /// Runs the frame at `now`: the strip takes its start, shows once 300 ms have passed since,
    /// and, once the change has returned and the strip has shown long enough, ends unless `held`.
    /// The library's `copies` then decide how.
    fn tick(&mut self, now: f64, held: bool, copies: &[ManagedCopy]) -> Tick {
        if matches!(self.stage, Stage::Done(_)) && Review::of(copies).is_empty() {
            return Tick::Ends(Finish::Resolved);
        }
        let started = *self.started.get_or_insert(now);
        let due = started + REVEAL_AFTER.as_secs_f64();
        let ended = matches!(self.stage, Stage::Done(_));
        match self.reveal {
            Reveal::AtOnce => self.reveal = Reveal::At(now),
            Reveal::After if !ended && now >= due => self.reveal = Reveal::At(now),
            Reveal::After | Reveal::At(_) => {}
        }
        let revealing = (self.reveal == Reveal::After && !ended).then_some(due);
        if !matches!(self.stage, Stage::Landed(_) | Stage::Failed) {
            return Tick::Stays(revealing);
        }
        let ends = ends_at(self.reveal, *self.returned.get_or_insert(now));
        match held {
            true => Tick::Stays(revealing),
            false if now >= ends => Tick::Ends(self.finish(now, copies)),
            false => Tick::Stays(Some(revealing.map_or(ends, |due| due.min(ends)))),
        }
    }

    /// Ends the strip at `now`. Any copy that waits for the user, whichever change left it, turns
    /// it into the Done pill, which shows at once if it had not and counts the copies its Review
    /// lists.
    fn finish(&mut self, now: f64, copies: &[ManagedCopy]) -> Finish {
        match &self.stage {
            Stage::Landed(landing) => match Review::of(copies).len() {
                0 => Finish::Toast(self.activity.toast(landing)),
                waiting => {
                    self.stage = Stage::Done(waiting);
                    if !matches!(self.reveal, Reveal::At(_)) {
                        self.reveal = Reveal::At(now);
                    }
                    Finish::Done
                }
            },
            Stage::Failed => Finish::Closed,
            Stage::Working | Stage::Done(_) => Finish::Done,
        }
    }

    /// What the strip draws now.
    fn shown(&self) -> Shown {
        match (&self.stage, self.reveal) {
            (Stage::Done(waiting), _) => Shown::Done(*waiting),
            (_, Reveal::At(_)) => Shown::Working(self.percent),
            (_, Reveal::After | Reveal::AtOnce) => Shown::Blocker,
        }
    }

    /// The running pill's tooltip: what the change does, then the step it is on.
    fn tooltip(&self, place: impl Fn(&str) -> String) -> String {
        let title = self.activity.title();
        match &self.step {
            None => title,
            Some(step) if step.removing => format!(
                "{title}\nRemoving {} from {}",
                step.skill,
                place(&step.directory)
            ),
            Some(step) => format!(
                "{title}\nCopying {} → {}",
                step.skill,
                place(&step.directory)
            ),
        }
    }
}

/// When a strip that `reveal` shows may end for a change that returned at `returned`: at once if
/// it never showed, otherwise once it has shown for [`SHOWN_AT_LEAST`].
fn ends_at(reveal: Reveal, returned: f64) -> f64 {
    match reveal {
        Reveal::At(revealed) => returned.max(revealed + SHOWN_AT_LEAST.as_secs_f64()),
        Reveal::After | Reveal::AtOnce => returned,
    }
}
