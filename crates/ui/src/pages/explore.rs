//! The Explore page: the catalog's Trending skills, Popular creators, and Your repositories under
//! a search field, or the results a search and a picked source narrow them to, skills.sh's
//! appended below the local ones, each with its Install action, with one quiet line while the
//! catalog is offline, could not be refreshed, or needs a newer app (ADR 0014), and one while
//! installing needs Git (ADR 0015). Clicking a skill opens its detail dialog.

pub(crate) mod cards;
pub(crate) mod install;
pub(crate) mod query;
mod repositories;
mod results;
mod scope;
mod sections;
mod source_tag;
#[cfg(test)]
pub(crate) mod tests;

pub(crate) use repositories::added;
#[cfg(feature = "native-test")]
pub(crate) use repositories::{ADD, ADD_FIRST};
pub(crate) use results::row_key;
#[cfg(feature = "native-test")]
pub(crate) use sections::first_card;

use crate::git_setup;
use crate::shell::{Page, page_key};
use crate::state::{Route, State, WindowState};
use query::Source;
use rune::{El, TextEdit, Tx, WakeKey, col, row};
use rune_kit::{Kit, TextInput};
use skillbinder_design::icons::{CLOUD, GIT_BRANCH, SEARCH};
use skillbinder_design::library::TOOLBAR_HEIGHT;
use skillbinder_design::notice::glyph_notice;
use skillbinder_design::page;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{CatalogState, ExploreSnapshot, InstallAllOutcome, RepositoryId};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

/// How long the search rests after its last edit before skills.sh is asked.
const PAUSE: Duration = Duration::from_millis(300);
/// The pause's frames, apart from every other timer's.
const WAKE: WakeKey = WakeKey::new(6);

/// Explore's part of the window: its search, the source it is narrowed to, its expanded
/// repositories, and how their Install alls ended.
#[derive(Default)]
pub(crate) struct ExplorePage {
    search: TextEdit,
    source: Option<Source>,
    /// When skills.sh is asked for the search, on the window's clock, while its pause runs.
    asks_at: Option<f64>,
    /// The repositories whose rows show their skills.
    expanded: BTreeSet<RepositoryId>,
    /// How each repository's last Install all ended, until Explore closes (R5).
    summaries: BTreeMap<RepositoryId, InstallAllOutcome>,
    /// The repositories whose Install all was pressed and has not returned, which the engine
    /// may not show running yet.
    starting: BTreeSet<RepositoryId>,
}

impl ExplorePage {
    /// The window left Explore: its search, its source, and its Install all summaries go.
    pub(crate) fn leave(&mut self) {
        self.clear();
        self.summaries.clear();
    }

    /// Clears the search and the picked source.
    fn clear(&mut self) {
        self.search = TextEdit::default();
        self.source = None;
        self.asks_at = None;
    }

    /// Forgets the removed repository `id`: Explore stops narrowing to it or showing it expanded.
    pub(crate) fn forget(&mut self, id: &RepositoryId) {
        self.expanded.remove(id);
        self.source
            .take_if(|source| *source == Source::Repository(id.clone()));
    }

    /// The search as skills.sh is asked for it and the local skills are matched.
    fn query(&self) -> String {
        self.search.text.trim().to_lowercase()
    }
}

/// The page's part of the window, if one shows.
fn page(s: &mut State) -> Option<&mut ExplorePage> {
    s.window.as_mut().map(|window| &mut window.pages.explore)
}

/// The window arrived at a page: Explore fetches the catalog and lists the repositories again if
/// they are over an hour old.
pub(crate) fn opened(s: &State) {
    let route = s.window.as_ref().map(|window| window.nav.route());
    if route == Some(&Route::Explore) {
        s.svc.client.explore_opened();
    }
}

/// The search changed: skills.sh is asked for it once it rests for [`PAUSE`], and a search under
/// two characters clears skills.sh's results at once.
fn edited(s: &mut State, tx: &mut Tx) {
    let Some(page) = page(s) else {
        return;
    };
    let query = page.query();
    if query.chars().count() < 2 {
        page.asks_at = None;
        s.svc.client.search_skills_sh(&query);
        return;
    }
    let due = tx.clock() + PAUSE.as_secs_f64();
    page.asks_at = Some(due);
    tx.wake_at_key(WAKE, due);
}

/// Runs the pause's frame at `now`: skills.sh is asked once it is over.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) {
    let Some(page) = page(s) else {
        return;
    };
    match page.asks_at {
        Some(due) if now < due => tx.wake_at_key(WAKE, due),
        Some(_) => {
            page.asks_at = None;
            let query = page.query();
            s.svc.client.search_skills_sh(&query);
        }
        None => {}
    }
}

/// Narrows Explore to `source`, or back to every source with `None`, from its top.
pub(crate) fn pick(s: &mut State, source: Option<Source>, tx: &mut Tx) {
    if let Some(page) = page(s) {
        page.source = source;
        tx.scroll_to_instant(page_key(&Route::Explore), 0.0, 0.0);
    }
}

/// Whether installing waits on Git, which is missing.
pub(crate) fn git_missing(s: &State) -> bool {
    s.snapshot.bootstrap.git_version.is_none()
}

pub(crate) fn view(s: &State, window: &WindowState, k: &Kit) -> Page {
    let shown = &window.pages.explore;
    let explore = &s.snapshot.explore;
    let search = shown.query();
    let field = TextInput::new(&shown.search)
        .placeholder("Search skills")
        .label("Search skills")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(None)
        .on_edit_opt(|s: &mut State| page(s).map(|page| &mut page.search))
        .on_change(edited)
        .build(k)
        .key("explore-search")
        .grow(1.0);
    let toolbar = row().w_full().h(TOOLBAR_HEIGHT).items_center().child(field);
    let content = match search.is_empty() && shown.source.is_none() {
        true => sections::view(s, shown, k),
        false => results::view(s, shown, &search, k),
    };
    let body = col()
        .key("explore")
        .w_full()
        .gap(page::GAP)
        .children(catalog_line(explore, k))
        .children(git_line(s, k))
        .child(content);
    Page {
        toolbar: Some(toolbar),
        ..Page::plain(body)
    }
}

/// The quiet line saying why the catalog shown is not current, when it is not.
fn catalog_line(explore: &ExploreSnapshot, k: &Kit) -> Option<El> {
    let cached = explore.catalog.is_some();
    let line = match explore.state {
        CatalogState::Offline if cached => "Offline · showing the last catalog",
        CatalogState::Unavailable if cached => "Couldn't refresh the catalog",
        CatalogState::Outdated => "Update SkillBinder to see the latest catalog",
        CatalogState::Loading
        | CatalogState::Ready
        | CatalogState::Offline
        | CatalogState::Unavailable => return None,
    };
    let key = "explore-catalog-line";
    Some(glyph_notice(key, &CLOUD, style::CAPTION, line, k))
}

/// The quiet line that offers the app's Install Git action while Git is missing (I7).
fn git_line(s: &State, k: &Kit) -> Option<El> {
    let (key, line) = ("explore-git-line", install::NEEDS_GIT);
    git_missing(s).then(|| {
        row()
            .gap(space::MD)
            .items_center()
            .child(glyph_notice(key, &GIT_BRANCH, style::CAPTION, line, k))
            .child(git_setup::line_button(s, "explore-install-git", k))
    })
}
