//! A library skill's page: how its last update went, why it is out of step with its source, its
//! record, or its copies, then its `SKILL.md`. Its header leads back to Library and ends in the
//! skill's place trigger, Reinstall while its recorded content can be restored, and Update while
//! its source has a newer version.

mod header;
mod notes;
#[cfg(test)]
mod tests;

use crate::shell::Page;
use crate::snapshot_query::library_skill;
use crate::state::{Route, State, WindowState};
use rune::machine::Attempt;
use rune::{El, col, text};
use rune_kit::Kit;
use skillbinder_design::markdown::skill_file;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{AppResult, AppSnapshot, SkillId, SkillPreview};

/// The file the page shows.
const SKILL_FILE: &str = "SKILL.md";

/// The skill page's part of the window, until it leaves the page.
#[derive(Default)]
pub(crate) struct SkillPage {
    /// The newest read of the skill's file. An older read's result is dropped.
    read: Option<Attempt>,
    /// The file as last read, which shows until a newer read lands.
    file: Option<SkillPreview>,
}

/// The skill whose page the window shows.
fn shown(s: &State) -> Option<&SkillId> {
    match s.window.as_ref()?.nav.route() {
        Route::Skill(id) => Some(id),
        _ => None,
    }
}

/// The window arrived at a page: a skill's page reads its file, and its skill is New no longer.
pub(crate) fn opened(s: &mut State) {
    let Some(id) = shown(s).cloned() else {
        return;
    };
    if library_skill(&s.snapshot, &id).is_some_and(|skill| skill.new) {
        s.svc.client.mark_seen(id.clone());
    }
    read(s, id);
}

/// The library moved on from `previous`: when the shown skill's content changed, whoever changed
/// it, its page reads its file again.
pub(crate) fn follow(s: &mut State, previous: &AppSnapshot) {
    let Some(id) = shown(s) else {
        return;
    };
    let digest = |snapshot| library_skill(snapshot, id).map(|skill| &skill.digest);
    if digest(previous) != digest(&s.snapshot) {
        read(s, id.clone());
    }
}

fn read(s: &mut State, id: SkillId) {
    let attempt = s.attempts.next();
    let Some(window) = &mut s.window else {
        return;
    };
    window.pages.skill.read = Some(attempt);
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        let file = client.preview_skill(id, Some(SKILL_FILE.to_owned())).await;
        app.update(move |s, _| landed(s, attempt, file));
    });
}

/// Shows a read's file; a refused read shows in the error notice and keeps the file shown.
fn landed(s: &mut State, attempt: Attempt, file: AppResult<SkillPreview>) {
    let Some(window) = &mut s.window else {
        return;
    };
    let page = &mut window.pages.skill;
    if page.read != Some(attempt) {
        return;
    }
    match file {
        Ok(file) => page.file = Some(file),
        Err(error) => window.error = Some(error),
    }
}

/// Skill `id`'s page.
pub(crate) fn view(
    s: &State,
    window: &WindowState,
    id: &SkillId,
    k: &Kit,
    layer: &mut Vec<El>,
) -> Page {
    let file = window.pages.skill.file.as_ref();
    let body = col()
        .key("skill-page")
        .w_full()
        .gap(space::XL)
        .children(notes::view(s, window, id, k))
        .children(file.map(|file| contents(file, k)));
    Page {
        title: Some(header::title(id, k)),
        actions: header::actions(s, window, id, k, layer),
        toolbar: None,
        body,
    }
}

/// The skill's file, or why it cannot be shown.
fn contents(file: &SkillPreview, k: &Kit) -> El {
    match &file.text {
        Some(source) => skill_file::<State>(&format!("skill-{}", file.skill_id), source, k),
        None => text(file.unavailable.clone().unwrap_or_default())
            .key("skill-unavailable")
            .font(style::BODY_MD)
            .color(k.c.text_muted),
    }
}
