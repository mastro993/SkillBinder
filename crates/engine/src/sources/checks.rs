//! Checks of library skills' sources, run on their own thread and kept in memory: the next check
//! after launch replaces them.

use super::{CacheUser, GONE, cache_dir, checkout, refusal};
use crate::{
    git::Git,
    logging::{Area, Level, Logger},
    persistence, storage,
};
use skillbinder_proto::*;
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
    time::Instant,
};

/// A library skill whose source is due for a check, with the recorded tree it is compared
/// against.
pub(crate) struct Due {
    pub id: SkillId,
    pub source: SkillSource,
    pub recorded: String,
}

/// One skill's last check, which holds only while its source and record are unchanged.
struct Checked {
    source: SkillSource,
    recorded: String,
    at: u64,
    update: SkillUpdate,
}

#[derive(Default)]
struct State {
    checked: BTreeMap<SkillId, Checked>,
    running: bool,
}

/// Update states shared by the worker and the check thread.
#[derive(Clone, Default)]
pub(crate) struct Updates {
    state: Arc<Mutex<State>>,
}

/// A running check. Finishing it keeps its results; dropping it unfinished, as a panicking
/// check thread or one that never started does, ends the check without any, so later checks
/// and shutdown never wait on it.
#[must_use]
pub(crate) struct Running(Option<Updates>);

impl Running {
    /// Ends the check, keeping each result.
    pub(crate) fn finish(mut self, results: Vec<(Due, UpdateCheck)>) {
        if let Some(updates) = self.0.take() {
            updates.finish(results);
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(updates) = self.0.take() {
            updates.finish(Vec::new());
        }
    }
}

impl Updates {
    fn lock(&self) -> AppResult<MutexGuard<'_, State>> {
        self.state
            .lock()
            .map_err(storage::error("locking the update check state"))
    }

    /// The update state of each of `skills` whose last check still describes its source and
    /// record.
    pub(crate) fn current(&self, skills: &[Skill]) -> AppResult<BTreeMap<SkillId, SkillUpdate>> {
        let state = self.lock()?;
        Ok(skills
            .iter()
            .filter_map(|skill| {
                let checked = state.checked.get(&skill.id)?;
                (skill.source.as_ref() == Some(&checked.source)
                    && skill.recorded == checked.recorded)
                    .then(|| (skill.id.clone(), checked.update.clone()))
            })
            .collect())
    }

    /// Starts a check of the skills with a source not checked for their current record within
    /// `max_age` seconds, returning them with the guard that ends the check. `None` while another
    /// check runs or when no skill is due.
    pub(crate) fn begin(
        &self,
        skills: &[Skill],
        max_age: u64,
    ) -> AppResult<Option<(Vec<Due>, Running)>> {
        let mut state = self.lock()?;
        if state.running {
            return Ok(None);
        }
        let now = persistence::now();
        let due: Vec<_> = skills
            .iter()
            .filter_map(|skill| {
                let source = skill.source.as_ref().filter(|source| !source.pinned())?;
                let fresh = state.checked.get(&skill.id).is_some_and(|checked| {
                    &checked.source == source
                        && checked.recorded == skill.recorded
                        && now.saturating_sub(checked.at) < max_age
                });
                (!fresh).then(|| Due {
                    id: skill.id.clone(),
                    source: source.clone(),
                    recorded: skill.recorded.clone(),
                })
            })
            .collect();
        state.running = !due.is_empty();
        Ok(state.running.then(|| (due, Running(Some(self.clone())))))
    }

    /// Whether a check is running.
    pub(crate) fn running(&self) -> AppResult<bool> {
        Ok(self.lock()?.running)
    }

    /// Waits for the running check's thread to end, so its Git child stops writing the cache
    /// before the library lock is released. Git's timeouts bound the wait, and the check's
    /// `Running` guard ends it however its thread exits.
    pub(crate) fn wait_for_shutdown(&self) {
        while self.state.lock().is_ok_and(|state| state.running) {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Ends the running check, keeping each result.
    fn finish(&self, results: Vec<(Due, UpdateCheck)>) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        state.running = false;
        let at = persistence::now();
        for (due, check) in results {
            let checked = Checked {
                source: due.source,
                recorded: due.recorded,
                at,
                update: SkillUpdate {
                    check,
                    failure: None,
                },
            };
            state.checked.insert(due.id, checked);
        }
    }

    /// Records that `id`'s record now holds its source's content, the tree `recorded`.
    pub(crate) fn current_with(&self, id: SkillId, source: SkillSource, recorded: String) {
        if let Ok(mut state) = self.state.lock() {
            let update = SkillUpdate {
                check: UpdateCheck::UpToDate,
                failure: None,
            };
            let at = persistence::now();
            state.checked.insert(
                id,
                Checked {
                    source,
                    recorded,
                    at,
                    update,
                },
            );
        }
    }

    /// Records why updating `skill` failed, beside its last check. Without a check that still
    /// describes it, the skill is due for one, and the failure shows until then.
    pub(crate) fn failed(&self, skill: &Skill, message: String) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        let current = state.checked.get(&skill.id).is_some_and(|checked| {
            skill.source.as_ref() == Some(&checked.source) && skill.recorded == checked.recorded
        });
        if let (false, Some(source)) = (current, &skill.source) {
            let checked = Checked {
                source: source.clone(),
                recorded: skill.recorded.clone(),
                at: 0,
                update: SkillUpdate {
                    check: UpdateCheck::Available,
                    failure: None,
                },
            };
            state.checked.insert(skill.id.clone(), checked);
        }
        if let Some(checked) = state.checked.get_mut(&skill.id) {
            checked.update.failure = Some(message);
        }
    }
}

/// Checks each due skill, fetching each source repository and ref once.
pub(crate) fn check(
    git: &Git,
    data_dir: &Path,
    due: Vec<Due>,
    log: &Logger,
) -> Vec<(Due, UpdateCheck)> {
    let started = Instant::now();
    let mut groups: BTreeMap<(String, Option<String>), Vec<Due>> = BTreeMap::new();
    for skill in due {
        let key = (skill.source.url.clone(), skill.source.reference.clone());
        groups.entry(key).or_default().push(skill);
    }
    let mut results = Vec::new();
    for skills in groups.into_values() {
        let checks = check_group(git, data_dir, &skills, log);
        results.extend(skills.into_iter().zip(checks));
    }
    let count = |wanted: fn(&UpdateCheck) -> bool| {
        results.iter().filter(|(_, check)| wanted(check)).count()
    };
    log.event(Level::Info, Area::Update, "check finished")
        .field("checked", results.len())
        .field("updates", count(|check| *check == UpdateCheck::Available))
        .field(
            "failed",
            count(|check| matches!(check, UpdateCheck::Failed(_))),
        )
        .took(started);
    results
}

/// Checks skills that share a source repository and ref, logging one line for them when any
/// check fails: the first failure's, naming every skill whose check failed.
fn check_group(git: &Git, data_dir: &Path, skills: &[Due], log: &Logger) -> Vec<UpdateCheck> {
    let Some(first) = skills.first() else {
        return Vec::new();
    };
    let (mut slugs, mut first_error) = (Vec::new(), None);
    let cache = cache_dir(data_dir, CacheUser::Check, &first.source);
    let checks = match git.fetch_source(&cache, &first.source, log, Area::Update) {
        Err(error) => {
            slugs = skills.iter().map(|skill| skill.id.as_str()).collect();
            let check = failed(&error);
            first_error = Some(error);
            vec![check; skills.len()]
        }
        Ok(()) => skills
            .iter()
            .map(|skill| {
                check_skill(git, data_dir, &cache, skill).unwrap_or_else(|error| {
                    slugs.push(skill.id.as_str());
                    let check = failed(&error);
                    first_error.get_or_insert(error);
                    check
                })
            })
            .collect(),
    };
    if let Some(error) = &first_error {
        let mut event = log
            .failure(
                Level::Warn,
                Area::Update,
                ("source check failed", "source check stopped at quit"),
                error,
            )
            .field("url", &first.source.url);
        if let Some(reference) = &first.source.reference {
            event = event.field("ref", reference);
        }
        drop(event.field("slugs", slugs.join(",")));
    }
    checks
}

/// What a skill's check shows when it could not be made.
fn failed(error: &AppError) -> UpdateCheck {
    UpdateCheck::Failed(format!("Couldn't check for updates: {}", error.message))
}

/// Checks one skill against its source, already fetched into `cache`.
fn check_skill(git: &Git, data_dir: &Path, cache: &Path, skill: &Due) -> AppResult<UpdateCheck> {
    // Records hold the tree id Git stores, so an unchanged folder is known from its tree object
    // alone, without fetching or writing its files. A folder whose files only materialize
    // differently, such as one with links, falls through to the checkout.
    match git.source_tree(cache, &skill.source.path)? {
        Some(tree) if tree == skill.recorded => return Ok(UpdateCheck::UpToDate),
        None => return Ok(UpdateCheck::Failed(GONE.to_owned())),
        Some(_) => {}
    }
    let staging = data_dir
        .join("staging")
        .join(format!("check-{}", uuid::Uuid::new_v4()));
    let fetched = checkout(git, cache, &skill.source, &staging, skill.id.as_str());
    let _ = fs::remove_dir_all(&staging);
    Ok(match fetched? {
        None => UpdateCheck::Failed(GONE.to_owned()),
        Some(inspection) if inspection.tree == skill.recorded => UpdateCheck::UpToDate,
        // An update would be refused, so the skill has none to offer.
        Some(inspection) => refusal(&inspection).map_or(UpdateCheck::Available, |why| {
            UpdateCheck::Failed(why.update_text().to_owned())
        }),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_check_ends_however_its_thread_exits() {
        let skill = Skill {
            id: SkillId("sourced".to_owned()),
            presets: Default::default(),
            folder_id: None,
            digest: String::new(),
            file_count: 1,
            total_bytes: 1,
            imported_at: None,
            source: Some(SkillSource {
                url: "https://example.com/skills.git".to_owned(),
                reference: None,
                path: "sourced".to_owned(),
            }),
            recorded: "0".repeat(40),
            drift: None,
            new: false,
        };
        let updates = Updates::default();
        let (due, running) = updates
            .begin(std::slice::from_ref(&skill), 0)
            .unwrap()
            .unwrap();
        assert_eq!(due.len(), 1);
        assert!(
            updates
                .begin(std::slice::from_ref(&skill), 0)
                .unwrap()
                .is_none()
        );
        // A thread that panics drops its guard unfinished.
        let _ = std::thread::spawn(move || {
            let _running = running;
            panic!("check failed");
        })
        .join();
        assert!(!updates.running().unwrap());
        updates.wait_for_shutdown();
        assert!(updates.begin(&[skill], 0).unwrap().is_some());
    }
}
