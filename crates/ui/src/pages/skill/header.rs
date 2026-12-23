//! The page's header: Library, then the skill's slug, and at its end the skill's place trigger,
//! Reinstall, and Update. The two buttons do nothing while anything blocks, and without Git they
//! stay and say they need it (ADR 0011).

use super::changed;
use crate::dialogs::update_review;
use crate::place_popover::{self, Fit};
use crate::presets::resolved_active;
use crate::short_work;
use crate::skill_updates::{CHECK_NEEDS_GIT, has_update};
use crate::snapshot_query::{Places, library_skill};
use crate::state::{Route, State, WindowState};
use rune::El;
use rune_kit::{Button, ControlSize, Kit};
use skillbinder_design::breadcrumb::{breadcrumb, crumb};
use skillbinder_proto::{Drift, SkillId};

const REINSTALL_NEEDS_GIT: &str = "Install Git to reinstall";

pub(super) fn title(id: &SkillId, k: &Kit) -> El {
    let open = |s: &mut State| s.navigate(|nav| nav.go(Route::Library));
    breadcrumb([crumb("crumb-library", "Library", open, k)], id.as_str(), k)
}

pub(super) fn actions(
    s: &State,
    window: &WindowState,
    id: &SkillId,
    k: &Kit,
    layer: &mut Vec<El>,
) -> Vec<El> {
    let drift = library_skill(&s.snapshot, id).and_then(|skill| skill.drift);
    let skill = id.clone();
    let reinstall = (drift == Some(Drift::Restorable)).then(|| {
        let reinstall = move |s: &mut State| reinstall(s, &skill);
        action(s, "Reinstall", REINSTALL_NEEDS_GIT, reinstall, k).key(format!("reinstall-{id}"))
    });
    let skill = id.clone();
    let update = has_update(&s.snapshot, id).then(|| {
        let key = format!("update-page-{id}");
        let opener = key.clone();
        let review = move |s: &mut State| update_review::open(s, skill.clone(), opener.clone());
        action(s, "Update", CHECK_NEEDS_GIT, review, k).key(key)
    });
    let place = place(s, window, id, k, layer);
    [place, reinstall, update].into_iter().flatten().collect()
}

/// The skill's place trigger, while the active preset exists.
fn place(
    s: &State,
    window: &WindowState,
    id: &SkillId,
    k: &Kit,
    layer: &mut Vec<El>,
) -> Option<El> {
    let library = &s.snapshot.library.as_ref()?.library;
    let active = resolved_active(&library.presets, &library.active_preset)?;
    let skill = library_skill(&s.snapshot, id)?;
    let places = Places::new(&s.snapshot);
    let open = window.pages.popover.as_ref() == Some(id);
    let fit = Fit {
        narrow: false,
        grid: false,
    };
    let places = places.of(skill, &active.id);
    Some(place_popover::trigger(s, &places, open, fit, k, layer))
}

/// A header button that needs Git, which `needs_git` says while none is found.
fn action(
    s: &State,
    label: &str,
    needs_git: &str,
    press: impl Fn(&mut State) + 'static,
    k: &Kit,
) -> El {
    let button = Button::new(label).control_size(ControlSize::Small);
    match s.snapshot.bootstrap.git_version {
        None => button.help(needs_git).aria_disabled(true).build(k),
        Some(_) => button
            .aria_disabled(s.gate.blocked(&s.snapshot))
            .on_press(press)
            .build(k),
    }
}

/// Restores the content `skill`'s record holds, as the window's short work.
fn reinstall(s: &mut State, skill: &SkillId) {
    let (id, client) = (skill.clone(), s.svc.client.clone());
    let restored = id.clone();
    short_work::run(
        s,
        async move { client.reinstall_skill(id).await },
        move |s, result| {
            if result.is_ok() {
                changed(s, &restored);
            }
        },
    );
}
