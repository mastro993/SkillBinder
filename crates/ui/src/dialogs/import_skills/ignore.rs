//! Ignoring found skills from the dialog, through [`skillbinder_client::Client::set_ignored`]
//! (ADR 0033). An ignore names a slug everywhere and is saved at once, with no toast: the
//! Ignored group is its undo. Once saved, the Ignored header, or the skill brought back,
//! flashes once (I4, I7), in the dialog that started the save alone.

use super::{ImportSkills, edit, open_in};
use crate::state::State;
use rune::machine::Attempt;
use skillbinder_proto::{AppResult, MAX_IMPORT};
use std::collections::BTreeSet;

/// What flashes once, and which flash it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Flash {
    /// A skill's key, or `None` for the Ignored header.
    key: Option<String>,
    /// Numbers the dialog's flashes, so each one plays from the start.
    count: u64,
}

impl Flash {
    /// The flash's element key, new for each flash, when it flashes the skill `key`, or the
    /// Ignored header for `None`.
    pub(super) fn on(&self, key: Option<&str>) -> Option<String> {
        (self.key.as_deref() == key).then(|| format!("import-flash-{}", self.count))
    }
}

/// Ignores `rows`, each a slug and its key, dropping their ticks at once.
pub(super) fn ignore_found(s: &mut State, rows: &[(String, String)]) {
    let Some(opened) = opened(s) else {
        return;
    };
    let (slugs, keys): (Vec<String>, Vec<String>) = rows.iter().cloned().unzip();
    edit(s, |dialog| untick(&mut dialog.ticked, &keys));
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let result = client.set_ignored(slugs, true).await;
        app.update(move |s, tx| {
            ignored(s, opened, result, None);
            tx.animated();
        });
    });
}

/// Stops ignoring the skill `slug`, `key`, which comes back ticked when `tick` and the cap
/// allow (I7).
pub(super) fn stop_ignoring(s: &mut State, slug: &str, key: &str, tick: bool) {
    let Some(opened) = opened(s) else {
        return;
    };
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    let (slug, key) = (slug.to_owned(), key.to_owned());
    s.svc.client.runtime().spawn(async move {
        let result = client.set_ignored(vec![slug], false).await;
        app.update(move |s, tx| {
            stopped(s, opened, result, key, tick);
            tx.animated();
        });
    });
}

/// Brings the skill `key` back in dialog `opened` once its stop is saved, ticked when `tick`
/// and the cap allow.
pub(super) fn stopped(
    s: &mut State,
    opened: Attempt,
    result: AppResult<()>,
    key: String,
    tick: bool,
) {
    if result.is_ok() && tick {
        edit_in(s, opened, |dialog| retick(&mut dialog.ticked, &key));
    }
    ignored(s, opened, result, Some(key));
}

/// Flashes the Ignored header, or the skill `key`, in dialog `opened` once an ignore or a stop
/// is saved; the snapshot it published lists the skill in its new place. A refusal shows why.
pub(super) fn ignored(s: &mut State, opened: Attempt, result: AppResult<()>, key: Option<String>) {
    match result {
        Ok(()) => edit_in(s, opened, |dialog| flash(dialog, key)),
        Err(error) => {
            if let Some(window) = &mut s.window {
                window.error = Some(error);
            }
        }
    }
}

/// Which dialog is open.
fn opened(s: &mut State) -> Option<Attempt> {
    open_in(s.window.as_mut()).map(|dialog| dialog.opened)
}

/// Runs `change` on dialog `opened` while it is the open one.
fn edit_in(s: &mut State, opened: Attempt, change: impl FnOnce(&mut ImportSkills)) {
    edit(s, |dialog| {
        if dialog.opened == opened {
            change(dialog);
        }
    });
}

/// Starts the dialog's next flash, on the skill `key` or the Ignored header.
fn flash(dialog: &mut ImportSkills, key: Option<String>) {
    let count = dialog.flash.as_ref().map_or(0, |flash| flash.count + 1);
    dialog.flash = Some(Flash { key, count });
}

/// Drops the ignored `keys` from the ticks.
fn untick(ticked: &mut Option<BTreeSet<String>>, keys: &[String]) {
    if let Some(ticked) = ticked.as_mut() {
        ticked.retain(|key| !keys.contains(key));
    }
}

/// Ticks `key` again while the cap allows.
fn retick(ticked: &mut Option<BTreeSet<String>>, key: &str) {
    let ticked = ticked.get_or_insert_default();
    if ticked.len() < MAX_IMPORT {
        ticked.insert(key.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|key| (*key).to_owned()).collect()
    }

    #[test]
    fn ignoring_drops_the_ticks_of_the_ignored_skills_alone() {
        let mut ticked = Some(keys(&["a", "b", "c"]));
        untick(&mut ticked, &["a".to_owned(), "c".to_owned()]);
        assert_eq!(ticked, Some(keys(&["b"])));
        let mut none = None;
        untick(&mut none, &["a".to_owned()]);
        assert_eq!(none, None);
    }

    #[test]
    fn a_skill_brought_back_is_ticked_again_while_the_cap_allows() {
        let mut ticked = Some(BTreeSet::new());
        retick(&mut ticked, "a");
        assert_eq!(ticked, Some(keys(&["a"])));
        let mut full = Some((0..MAX_IMPORT).map(|n| n.to_string()).collect());
        retick(&mut full, "a");
        assert!(full.is_some_and(|ticked| !ticked.contains("a")));
    }

    #[test]
    fn each_flash_plays_from_the_start_on_its_own_place() {
        let mut dialog = ImportSkills::new("library-scan", Attempt::default());
        flash(&mut dialog, None);
        let first = dialog.flash.clone();
        flash(&mut dialog, Some("a".to_owned()));
        let second = dialog.flash.clone();
        let on = |flash: &Option<Flash>, key| flash.as_ref().and_then(|flash| flash.on(key));
        assert_eq!(on(&first, None), Some("import-flash-0".to_owned()));
        assert_eq!(on(&first, Some("a")), None);
        assert_eq!(on(&second, Some("a")), Some("import-flash-1".to_owned()));
        assert_eq!(on(&second, None), None);
    }
}
