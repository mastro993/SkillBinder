//! The Import skills dialog (ADR 0008, design D1 to D13): it scans afresh, prepares one plan for
//! every found skill not in library (ADR 0009), and imports the ticked ones under the progress
//! strip. Ignored skills are listed apart and never offered (ADR 0033, I1 to I12). Library's Scan
//! for skills and its empty state open it; a place's page opens it with only its own found skills
//! (ADR 0036, U6). Onboarding's import step holds a list of its own, which its Review list opens
//! ending with Done (O7).

mod entry;
mod ignore;
mod ignored;
mod rows;
#[cfg(test)]
pub(crate) mod tests;
mod versions;
mod view;

pub(crate) use entry::{scan_action, scan_button};
pub(crate) use view::changed_line;
pub(super) use view::view;

use super::DialogState;
use crate::activity::{Activity, Landing};
use crate::flash::Flash;
use crate::pages::import::list::{
    Selection, default_ticks, groups, narrowed, rows, selection, tick_all,
};
use crate::state::{State, WindowState};
use crate::strip;
use rune::TextEdit;
use rune::machine::Attempt;
use skillbinder_proto::{
    AppResult, AppSnapshot, CandidateId, ErrorCategory, FoundImport, ImportPlan, ImportSelection,
};
use std::collections::{BTreeMap, BTreeSet};

/// How the dialog ends (O7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// Library's: Cancel, and "Import N skills", which imports the ticked skills.
    Import,
    /// Onboarding's Review list: Done alone, which keeps the ticks and chosen versions for the
    /// step, whose Import is the one that imports. Your agents are its one place, so the list
    /// names none.
    Done,
}

/// Where the dialog is.
pub(crate) enum Phase {
    /// The scan and its plan are being prepared.
    Scanning,
    /// The scan or the preparation failed, for this reason.
    Failed(String),
    /// The scan found no skill that is not in library.
    Empty,
    Ready(Box<FoundImport>),
}

pub(crate) struct ImportSkills {
    /// Which dialog this is, so a save it starts changes it alone once it lands.
    opened: Attempt,
    /// The keys of the only found skills it lists; `None` lists every one.
    only: Option<BTreeSet<String>>,
    end: End,
    phase: Phase,
    /// Ticked found skills by key; `None` until the first list shows and ticks its defaults.
    ticked: Option<BTreeSet<String>>,
    /// The version chosen for a found skill, by key, instead of its preferred one.
    choices: BTreeMap<String, CandidateId>,
    /// The keys whose versions are shown.
    expanded: BTreeSet<String>,
    acknowledge_invalid: bool,
    search: TextEdit,
    /// The skill whose chosen version is being planned, and that planning (D9).
    choosing: Option<(String, Attempt)>,
    /// Import was refused because the list changed, so it was prepared again (D11).
    changed: bool,
    /// The preparation the dialog waits for.
    pending: Option<Attempt>,
    /// Whether the Ignored group is open; it starts closed in every dialog (I5).
    ignored_open: bool,
    /// What flashes once: the Ignored group's header, or a row brought back (I4, I7).
    flash: Option<Flash>,
    /// The key of the control that opened it, which takes the focus back once it closes.
    opener: String,
}

impl ImportSkills {
    /// The dialog `opened` in its Scanning state, with nothing ticked until its first list
    /// shows.
    fn new(opener: &str, only: Option<BTreeSet<String>>, end: End, opened: Attempt) -> Self {
        Self {
            opened,
            only,
            end,
            phase: Phase::Scanning,
            ticked: None,
            choices: BTreeMap::new(),
            expanded: BTreeSet::new(),
            acknowledge_invalid: false,
            search: TextEdit::default(),
            choosing: None,
            changed: false,
            pending: None,
            ignored_open: false,
            flash: None,
            opener: opener.to_owned(),
        }
    }

    pub(crate) fn phase(&self) -> &Phase {
        &self.phase
    }

    /// Whether the shown list was prepared again because an import found it changed (D11).
    pub(crate) fn changed(&self) -> bool {
        self.changed
    }

    /// What Import takes from `found`, and whether it can run now.
    pub(crate) fn offer(&self, found: &FoundImport, snapshot: &AppSnapshot) -> (Selection, bool) {
        let chosen = self.chosen(found, snapshot);
        let ready = chosen.ready(self.acknowledge_invalid) && !self.busy();
        (chosen, ready)
    }

    /// What Import takes from `found` with the dialog's ticks, never an ignored skill.
    fn chosen(&self, found: &FoundImport, snapshot: &AppSnapshot) -> Selection {
        let ticked = self.ticked.clone().unwrap_or_default();
        let groups = groups(found, &snapshot.workspaces, &snapshot.ignored);
        selection(&groups, &ticked)
    }

    /// Whether a preparation or a version choice is in flight.
    fn busy(&self) -> bool {
        self.pending.is_some() || self.choosing.is_some()
    }

    /// Whether the shown list is being prepared again.
    pub(crate) fn refreshing(&self) -> bool {
        self.pending.is_some() && matches!(self.phase, Phase::Ready(_))
    }

    /// The ticks, which a shown list always has.
    fn ticks(&mut self) -> &mut BTreeSet<String> {
        self.ticked.get_or_insert_with(BTreeSet::new)
    }

    /// The phase that shows `found`: the ticks and versions chosen before that it still lists,
    /// or every importable valid skill ticked the first time.
    fn list(&mut self, found: FoundImport, snapshot: &AppSnapshot) -> Phase {
        let found = narrowed(found, self.only.as_ref());
        let groups = groups(&found, &snapshot.workspaces, &snapshot.ignored);
        let listed: BTreeSet<&str> = rows(&groups).map(|row| row.key()).collect();
        match self.ticked.as_mut() {
            Some(ticked) => ticked.retain(|key| listed.contains(key.as_str())),
            None => self.ticked = Some(default_ticks(&groups)),
        }
        let planned: BTreeSet<&CandidateId> = found
            .plan
            .items
            .iter()
            .map(|item| &item.candidate_id)
            .collect();
        self.choices.retain(|_, id| planned.contains(id));
        drop(groups);
        let nothing = found
            .scan
            .candidates
            .iter()
            .all(|candidate| candidate.in_library().is_some());
        if nothing {
            Phase::Empty
        } else {
            Phase::Ready(Box::new(found))
        }
    }
}

/// The list an edit or an answer goes to in `window`: the open Import skills dialog, else
/// onboarding's, which never shows beside it. That one outlives Review list's dialog, so ticks
/// need no copying and an answer that lands after Done still reaches the step (O7).
fn open_in(window: Option<&mut WindowState>) -> Option<&mut ImportSkills> {
    let window = window?;
    match &mut window.dialog {
        DialogState::ImportSkills(dialog) => Some(dialog),
        _ => window.onboarding.import.as_deref_mut(),
    }
}

/// Runs `edit` on the list [`open_in`] finds.
fn edit(s: &mut State, edit: impl FnOnce(&mut ImportSkills)) {
    if let Some(dialog) = open_in(s.window.as_mut()) {
        edit(dialog);
    }
}

/// Opens the dialog in its Scanning state, focus returning to the control keyed `opener` once it
/// closes, and starts the scan. It lists only the found skills keyed `only`, or every one without
/// them. Nothing opens while a change blocks the window.
pub(crate) fn open(s: &mut State, opener: &str, only: Option<BTreeSet<String>>) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let opened = s.attempts.next();
    let Some(window) = &mut s.window else {
        return;
    };
    let dialog = ImportSkills::new(opener, only, End::Import, opened);
    window.dialog = DialogState::ImportSkills(Box::new(dialog));
    prepare(s);
}

/// Gives onboarding's import step its list in the Scanning state, unless it has one, and starts
/// the scan. The control keyed `review` opens it, and takes the focus back.
pub(crate) fn start_first(s: &mut State, review: &str) {
    let window = s.window.as_mut();
    let Some(window) = window.filter(|window| window.onboarding.import.is_none()) else {
        return;
    };
    let list = ImportSkills::new(review, None, End::Done, s.attempts.next());
    window.onboarding.import = Some(Box::new(list));
    prepare(s);
}

/// Opens onboarding's list in the dialog, its Ignored group collapsed (I5) and nothing left to
/// flash.
pub(crate) fn review_first(s: &mut State) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    let Some(window) = &mut s.window else {
        return;
    };
    if let Some(list) = window.onboarding.import.as_deref_mut() {
        list.ignored_open = false;
        list.flash = None;
        window.dialog = DialogState::FirstImport;
    }
}

/// Scans and prepares the plan, with the dialog's version choices. A shown list stays while it
/// is prepared again.
pub(crate) fn prepare(s: &mut State) {
    let attempt = s.attempts.next();
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    dialog.pending = Some(attempt);
    if !matches!(dialog.phase, Phase::Ready(_)) {
        dialog.phase = Phase::Scanning;
    }
    let versions: Vec<CandidateId> = dialog.choices.values().cloned().collect();
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let result = client.prepare_found_import(versions).await;
        app.update(move |s, tx| {
            prepared(s, attempt, result);
            tx.animated();
        });
    });
}

/// Shows the answer to preparation `attempt`, if the dialog still waits for it.
fn prepared(s: &mut State, attempt: Attempt, result: AppResult<FoundImport>) {
    let snapshot = &s.snapshot;
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    if dialog.pending != Some(attempt) {
        return;
    }
    dialog.pending = None;
    dialog.phase = match result {
        Err(error) => Phase::Failed(error.message),
        Ok(found) => dialog.list(found, snapshot),
    };
}

/// Plans version `id` for the skill `key`, keeping every tick (D9).
fn choose_version(s: &mut State, key: &str, id: &CandidateId) {
    let attempt = s.attempts.next();
    let Some(dialog) = open_in(s.window.as_mut()) else {
        return;
    };
    let Phase::Ready(found) = &dialog.phase else {
        return;
    };
    if dialog.busy() {
        return;
    }
    let plan = found.plan.id.clone();
    dialog.choices.insert(key.to_owned(), id.clone());
    dialog.choosing = Some((key.to_owned(), attempt));
    let (app, client, id) = (s.svc.app.clone(), s.svc.client.clone(), id.clone());
    s.svc.client.runtime().spawn(async move {
        let result = client.prepare_import_version(plan, id).await;
        app.update(move |s, tx| {
            version_planned(s, attempt, result);
            tx.animated();
        });
    });
}

/// Shows the plan version choice `attempt` made. A plan that expired, or a library that changed,
/// prepares the whole list again; any other refusal drops the choice and shows why.
fn version_planned(s: &mut State, attempt: Attempt, result: AppResult<ImportPlan>) {
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::ImportSkills(dialog) = &mut window.dialog else {
        return;
    };
    let Some((key, _)) = dialog
        .choosing
        .take_if(|(_, planning)| *planning == attempt)
    else {
        return;
    };
    let Phase::Ready(found) = &mut dialog.phase else {
        return;
    };
    match result {
        Ok(plan) => found.plan = plan,
        Err(error) if error.category == ErrorCategory::Stale => prepare(s),
        Err(error) => {
            dialog.choices.remove(&key);
            window.error = Some(error);
        }
    }
}

/// The ticked skills Import applies, or `None` while it is unavailable; an expired plan is
/// prepared again with the same ticks instead (D11).
pub(crate) fn ticked(s: &mut State) -> Option<ImportSelection> {
    if s.gate.blocked(&s.snapshot) {
        return None;
    }
    let snapshot = &s.snapshot;
    let list = open_in(s.window.as_mut())?;
    let Phase::Ready(found) = &list.phase else {
        return None;
    };
    let (chosen, ready) = list.offer(found, snapshot);
    if !ready {
        return None;
    }
    let now = u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(u64::MAX);
    if now >= found.plan.expires_at {
        prepare_changed(s);
        return None;
    }
    Some(ImportSelection {
        plan: found.plan.id.clone(),
        skills: chosen.ids,
        acknowledge_invalid: list.acknowledge_invalid,
    })
}

/// Prepares the list again, saying that it changed (D11).
pub(crate) fn prepare_changed(s: &mut State) {
    edit(s, |list| list.changed = true);
    prepare(s);
}

/// Imports the ticked skills under the progress strip, closing the dialog.
fn import(s: &mut State) {
    let Some(import) = ticked(s) else {
        return;
    };
    let Some(window) = &mut s.window else {
        return;
    };
    let DialogState::ImportSkills(dialog) = std::mem::take(&mut window.dialog) else {
        return;
    };
    let client = s.svc.client.clone();
    let activity = Activity::Importing {
        skills: import.skills.len(),
    };
    let imported = async move {
        let outcome = client
            .apply_import(import.plan, import.skills, import.acknowledge_invalid)
            .await?;
        Ok(Landing {
            imported: outcome.imported.len(),
        })
    };
    strip::block(s, activity, imported, move |s, result| {
        returned(s, dialog, result);
    });
}

/// The import returned: a refusal because the list changed reopens `dialog` in place of the
/// error, preparing it again with the same ticks.
fn returned(s: &mut State, dialog: Box<ImportSkills>, result: AppResult<Landing>) {
    let Err(error) = result else {
        return;
    };
    let Some(window) = &mut s.window else {
        return;
    };
    if error.category != ErrorCategory::Stale || !matches!(window.dialog, DialogState::None) {
        return;
    }
    window.error = None;
    window.dialog = DialogState::ImportSkills(dialog);
    prepare_changed(s);
}

/// Ticks or unticks the skill `key`.
fn toggle(s: &mut State, key: &str) {
    edit(s, |dialog| {
        let ticked = dialog.ticks();
        if !ticked.remove(key) {
            ticked.insert(key.to_owned());
        }
    });
}

/// Ticks the skills `keys` up to one import's worth, or unticks them all.
fn tick_every(s: &mut State, keys: &[String], on: bool) {
    edit(s, |dialog| tick_all(dialog.ticks(), keys, on));
}
