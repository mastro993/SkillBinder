//! The review list the Done pill's Review and the menu's attention item open: every copy that
//! waited for the user when it opened or starts waiting while it is open, whichever change left
//! it, each with the two answers its state offers. An answered row ends in a muted check and what was done. The Done pill and the
//! menu count the same copies. It also opens by itself once copies start asking, and for one
//! skill from its Library row, where it lists the copies a user kept too.

#[cfg(test)]
mod tests;
mod view;

pub(crate) use view::view;

use super::DialogState;
use crate::state::State;
use rune::machine::Attempt;
use skillbinder_proto::{AppResult, AppSnapshot, CopyChoice, CopyState, ManagedCopy, SkillId};
use std::collections::BTreeMap;

/// A copy the review lists, by directory and skill.
type Item = (String, SkillId);

/// The review's copies, each with why it needed the user when the review opened, which its row
/// keeps once answered, and what the user answered for each.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Review {
    /// The skill whose copies it lists, or none for every copy that waits.
    skill: Option<SkillId>,
    items: Vec<(Item, &'static str)>,
    answers: BTreeMap<Item, Answer>,
}

impl Review {
    /// The copies among `copies` that need the user now: those of skills active in their
    /// directory first, as a change writes them before it removes, then those of skills no longer
    /// active there.
    pub(crate) fn of(copies: &[ManagedCopy]) -> Self {
        Self::listing(copies, None)
    }

    /// `skill`'s copies among `copies` that are not applied, those the user kept included.
    pub(crate) fn of_skill(copies: &[ManagedCopy], skill: &SkillId) -> Self {
        Self::listing(copies, Some(skill))
    }

    fn listing(copies: &[ManagedCopy], skill: Option<&SkillId>) -> Self {
        let mut listed: Vec<_> = copies
            .iter()
            .filter(|copy| skill.is_none_or(|skill| &copy.skill == skill))
            .filter_map(|copy| {
                let choice = Choice::for_state(&copy.state, skill.is_some())?;
                let removing = matches!(
                    copy.state,
                    CopyState::Edited { active: false } | CopyState::NotRemoved(_)
                );
                let item = (copy.directory.clone(), copy.skill.clone());
                Some((removing, (item, choice.reason)))
            })
            .collect();
        listed.sort_by_key(|(removing, _)| *removing);
        Self {
            skill: skill.cloned(),
            items: listed.into_iter().map(|(_, item)| item).collect(),
            answers: BTreeMap::new(),
        }
    }

    /// The dialog's title: how many copies need attention, or the skill's.
    fn title(&self) -> String {
        match &self.skill {
            Some(_) => "Skill copies".to_owned(),
            None => attention_label(self.len()),
        }
    }

    /// How many copies it lists.
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no copy waits.
    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn lists(&self, item: &Item) -> bool {
        self.items.iter().any(|(listed, _)| listed == item)
    }

    /// Adds, after its rows, the copies among `copies` it would list now and does not yet.
    fn take_in(&mut self, copies: &[ManagedCopy]) {
        let now = Self::listing(copies, self.skill.as_ref());
        for (item, reason) in now.items {
            if !self.lists(&item) {
                self.items.push((item, reason));
            }
        }
    }

    /// How `item`'s row stands, given the library's `copies` now.
    fn row(&self, item: &Item, copies: &[ManagedCopy]) -> Row {
        let answer = self.answers.get(item).copied();
        if answer == Some(Answer::Skip) {
            return Row::Settled(Answer::Skip.settled());
        }
        let current = copies
            .iter()
            .find(|copy| copy.directory == item.0 && copy.skill == item.1);
        let kept = self.skill.is_some();
        // A copy the user just kept is skipped now, which a skill's review would offer again.
        let just_kept = |copy: &&ManagedCopy| {
            answer == Some(Answer::Keep) && matches!(copy.state, CopyState::Skipped)
        };
        let asking = current
            .filter(|copy| !just_kept(copy))
            .and_then(|copy| Some((Choice::for_state(&copy.state, kept)?, copy.clone())));
        match asking {
            Some((choice, copy)) => Row::Ask(choice, copy),
            None => Row::Settled(answer.map_or("Done", Answer::settled)),
        }
    }
}

/// The library's copies in `snapshot`.
pub(crate) fn library_copies(snapshot: &AppSnapshot) -> &[ManagedCopy] {
    snapshot
        .library
        .as_ref()
        .map_or(&[], |library| library.copies.as_slice())
}

/// How many copies in `snapshot` wait for the user, as the Done pill and the menu count them.
pub(crate) fn waiting_copies(snapshot: &AppSnapshot) -> usize {
    Review::of(library_copies(snapshot)).len()
}

/// How many of `skill`'s copies in `snapshot` are not applied, those the user kept included,
/// unless all are.
pub(crate) fn unsettled(snapshot: &AppSnapshot, skill: &SkillId) -> Option<String> {
    match Review::of_skill(library_copies(snapshot), skill).len() {
        0 => None,
        1 => Some("1 copy needs review".to_owned()),
        count => Some(format!("{count} copies need review")),
    }
}

/// `1 needs attention` or `<n> need attention`: the review's title, and the Done pill's label
/// after `Done · `.
pub(crate) fn attention_label(count: usize) -> String {
    match count {
        1 => "1 needs attention".to_owned(),
        count => format!("{count} need attention"),
    }
}

/// Opens the review of the copies that wait now, unless none does: copies settled meanwhile,
/// such as by a scan's retry, leave nothing to review.
pub(crate) fn open(s: &mut State) {
    let review = Review::of(library_copies(&s.snapshot));
    if let Some(window) = &mut s.window
        && !review.is_empty()
    {
        window.dialog = DialogState::CopiesReview(review);
    }
}

/// Opens the review of `skill`'s copies that are not applied, unless none is left.
pub(crate) fn open_skill(s: &mut State, skill: &SkillId) {
    let review = Review::of_skill(library_copies(&s.snapshot), skill);
    if let Some(window) = &mut s.window
        && !review.is_empty()
    {
        window.dialog = DialogState::CopiesReview(review);
    }
}

/// A copy that asked the user, in the state it asked in.
pub(crate) type Asked = (String, SkillId, CopyState);

/// `copy` as it asks now.
pub(crate) fn asked(copy: &ManagedCopy) -> Asked {
    let ManagedCopy {
        skill,
        directory,
        state,
    } = copy.clone();
    (directory, skill, state)
}

/// The copies in `snapshot` that ask the user.
fn asking(snapshot: &AppSnapshot) -> Vec<Asked> {
    let copies = library_copies(snapshot).iter();
    copies.filter(|copy| copy.asks()).map(asked).collect()
}

/// Opens the review by itself once copies start asking: each copy asks once, until it stops
/// asking. Nothing opens over the strip, whose Done pill counts them, or another dialog, or while
/// the window's short work runs, since a removal asks about the copies it leaves itself. An open
/// review takes in the copies it lists; another skill's wait, and open the review once it closes.
/// Returns whether what the window shows changed.
pub(crate) fn prompt(s: &mut State) -> bool {
    let asking = asking(&s.snapshot);
    let Some(window) = &mut s.window else {
        return false;
    };
    window.asked.retain(|asked| asking.contains(asked));
    let fresh = asking.iter().any(|asked| !window.asked.contains(asked));
    if !fresh || window.strip.is_some() || s.gate.attempt.is_some() {
        return false;
    }
    match &mut window.dialog {
        DialogState::None => {
            window.asked = asking;
            window.dialog = DialogState::CopiesReview(Review::of(library_copies(&s.snapshot)));
            true
        }
        DialogState::CopiesReview(review) => {
            review.take_in(library_copies(&s.snapshot));
            let shown =
                |(directory, skill, _): &Asked| review.lists(&(directory.clone(), skill.clone()));
            let taken: Vec<Asked> = asking
                .into_iter()
                .filter(|asked| shown(asked) && !window.asked.contains(asked))
                .collect();
            let took = !taken.is_empty();
            window.asked.extend(taken);
            took
        }
        DialogState::AddRepository(_)
        | DialogState::CopyChanged(_)
        | DialogState::DeleteFolder(_)
        | DialogState::DeletePreset(_)
        | DialogState::FirstLaunch(_)
        | DialogState::RemoveFromWorkspace(_)
        | DialogState::RemoveRepository(_)
        | DialogState::RemoveWorkspace(_)
        | DialogState::ResolveSync(_)
        | DialogState::SkillDetail(_)
        | DialogState::SkillPicker(_)
        | DialogState::Sync(_)
        | DialogState::UpdateReview(_)
        | DialogState::ImportSkills(_)
        | DialogState::InstallPlugin(_)
        | DialogState::UninstallPlugin(_)
        | DialogState::FirstImport => false,
    }
}

/// Counts every copy that asks now as asked, so the review does not open by itself right after
/// the Done pill closes, however it ends.
pub(crate) fn mark_asked(s: &mut State) {
    let asking = asking(&s.snapshot);
    if let Some(window) = &mut s.window {
        window.asked = asking;
    }
}

/// An answer a review row offers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Answer {
    Replace,
    Remove,
    Keep,
    Retry,
    Skip,
}

impl Answer {
    fn label(self) -> &'static str {
        match self {
            Self::Replace => "Replace",
            Self::Remove => "Remove",
            Self::Keep => "Keep",
            Self::Retry => "Retry",
            Self::Skip => "Skip",
        }
    }

    /// What the row says once the answer took effect.
    fn settled(self) -> &'static str {
        match self {
            Self::Replace => "Replaced",
            Self::Remove => "Removed",
            Self::Keep => "Kept",
            Self::Retry => "Done",
            Self::Skip => "Skipped",
        }
    }
}

/// Why a copy needs the user, and its answers: one, or two.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Choice {
    reason: &'static str,
    yes: Answer,
    no: Option<Answer>,
}

impl Choice {
    /// The choice `state` offers; a copy the user `kept` offers only to replace it.
    fn for_state(state: &CopyState, kept: bool) -> Option<Self> {
        let (reason, yes, no) = match state {
            CopyState::Conflict => ("Different copy there", Answer::Replace, Some(Answer::Keep)),
            CopyState::Edited { active: true } => {
                ("You changed it here", Answer::Replace, Some(Answer::Keep))
            }
            CopyState::Edited { active: false } => {
                ("You changed it here", Answer::Remove, Some(Answer::Keep))
            }
            CopyState::NotApplied(_) | CopyState::NotRemoved(_) => {
                ("Can't write the folder", Answer::Retry, Some(Answer::Skip))
            }
            CopyState::Skipped if kept => ("You kept your copy", Answer::Replace, None),
            CopyState::Applied | CopyState::Skipped => return None,
        };
        Some(Self { reason, yes, no })
    }
}

/// How a review row stands.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Row {
    /// It still needs the user, who has this choice about the copy.
    Ask(Choice, ManagedCopy),
    /// It is answered or settled, as this word says.
    Settled(&'static str),
}

/// Records `answer` for `copy` and carries it out as the window's short work; the row settles
/// once the copy no longer needs the user. Skip only settles the row. Refused while anything
/// blocks a change.
fn answer(s: &mut State, answer: Answer, copy: &ManagedCopy) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let Some(DialogState::CopiesReview(review)) = s.window.as_mut().map(|w| &mut w.dialog) else {
        return;
    };
    review
        .answers
        .insert((copy.directory.clone(), copy.skill.clone()), answer);
    // A new answer, Skip included, replaces what the last one's failure showed.
    if let Some(window) = &mut s.window {
        window.error = None;
    }
    let choice = match answer {
        Answer::Skip => return,
        Answer::Retry => None,
        Answer::Replace | Answer::Remove => Some(CopyChoice::Replace),
        Answer::Keep => Some(CopyChoice::Keep),
    };
    let attempt = s.attempts.next();
    s.gate.attempt = Some(attempt);
    let (app, client, copy) = (s.svc.app.clone(), s.svc.client.clone(), copy.clone());
    s.svc.client.runtime().spawn(async move {
        let result = match choice {
            Some(choice) => client.resolve_copy(&copy, choice).await,
            None => client.retry_copies().await,
        };
        app.update(move |s, _| answered(s, attempt, result));
    });
}

/// An answer's work returned: the gate takes changes again, and an answer that did not take
/// effect shows why while its row offers the answers again.
fn answered(s: &mut State, attempt: Attempt, result: AppResult<()>) {
    if s.gate.attempt == Some(attempt) {
        s.gate.attempt = None;
    }
    if let (Err(error), Some(window)) = (result, &mut s.window) {
        window.error = Some(error);
    }
}
