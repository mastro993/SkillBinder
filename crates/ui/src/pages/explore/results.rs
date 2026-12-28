//! Explore's results: source chips with their counts, the picked source's scope header, and one
//! list of rows, the catalog's most installs this week first, then your repositories' by name,
//! then skills.sh's in its order, or why none shows.

use super::cards::{installs, opens};
use super::query::{Found, Local, Remote, Source, new_in_library, remote};
use super::{ExplorePage, install, page, scope, source_tag};
use crate::skill_list::item::{description, lines, title};
use crate::skill_list::new_chip;
use crate::state::State;
use rune::{El, col, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::card_list::card_list;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::explore::CHIP_GAP;
use skillbinder_design::icons::{CLOUD, GLOBE, SEARCH};
use skillbinder_design::library::{ROW_GAP, ROW_MIN_HEIGHT, ROW_PADDING_X, ROW_PADDING_Y};
use skillbinder_design::notice::{glyph_notice, working_notice};
use skillbinder_design::page::GAP;
use skillbinder_design::tokens::text as style;
use skillbinder_proto::{Catalog, CatalogSkill};

/// The results for `search`, already lowercased, narrowed to the picked source. skills.sh's
/// follow the local ones unless a creator or one of your repositories is picked.
pub(super) fn view(s: &State, shown: &ExplorePage, search: &str, k: &Kit) -> El {
    let empty = Catalog::default();
    let explore = &s.snapshot.explore;
    let local = Local {
        catalog: explore.catalog.as_deref().unwrap_or(&empty),
        repositories: &explore.repositories,
    };
    let picked = shown.source.as_ref();
    let skills_sh = picked == Some(&Source::SkillsSh);
    let asks_skills_sh = picked.is_none() || skills_sh;
    let remote = remote(&s.snapshot, local, search);
    let appended: &[Found] = match &remote {
        Remote::Results(found) if asks_skills_sh => found,
        _ => &[],
    };
    let listed = local.results(search, picked);
    let found = listed.into_iter().map(Found::Skill);
    let rows: Vec<El> = found
        .chain(appended.iter().copied())
        .map(|found| {
            // A list narrowed to one source would repeat its tag on each row.
            let tag = match picked {
                None => source_tag::view(s, local, found, k),
                Some(_) => None,
            };
            result(s, found, tag, k)
        })
        .collect();
    let waiting = asks_skills_sh && remote == Remote::Searching;
    let why = skills_sh
        .then(|| nothing_asked(&remote, search, k))
        .flatten();
    let list = match (rows.is_empty(), why) {
        (false, _) => Some(card_list(rows, k).key("explore-results")),
        (true, Some(why)) => Some(why),
        (true, None) => (!waiting).then(|| no_match(shown.search.text.trim(), k)),
    };
    let line = asks_skills_sh.then(|| skills_sh_line(&remote, k)).flatten();
    col()
        .key("explore-narrowed")
        .w_full()
        .gap(GAP)
        .child(scope::chips(s, local, search, picked, &remote, k))
        .children(scope::header(s, shown, local, k))
        .children(list)
        .children(line)
}

/// The key of `found`'s row, which returns the focus from its dialog.
pub(crate) fn row_key(found: Found) -> String {
    format!("explore-result-{}", found.key())
}

/// A result: the name, the description, a meta line with its source `tag` and its installs, and
/// a failed install's error line; its Install action at its end.
fn result(s: &State, found: Found, tag: Option<El>, k: &Kit) -> El {
    let meta = [tag, installs(found, k)];
    let meta = row()
        .gap(CHIP_GAP)
        .items_center()
        .children(meta.into_iter().flatten());
    let title = title(found.name(), false, None, k);
    skill_row(s, found, row_key(found), title, Some(meta), k)
}

/// A skill of an expanded repository, under its row: the name with the New chip.
pub(super) fn listed(s: &State, skill: &CatalogSkill, k: &Kit) -> El {
    let found = Found::Skill(skill);
    let new = new_in_library(&s.snapshot, skill).map(|id| new_chip(id, k));
    let key = format!("explore-repository-skill-{}", found.key());
    let title = title(&skill.name, false, new, k);
    skill_row(s, found, key, title, None, k)
}

fn skill_row(s: &State, found: Found, key: String, title: El, meta: Option<El>, k: &Kit) -> El {
    let about = match found {
        Found::Skill(skill) => Some(skill.description.as_str()),
        Found::Result(_) => None,
    };
    let about = about.filter(|about| !about.is_empty());
    let about = about.map(|about| description(about, false, k));
    let words = [Some(title), about, meta, install::error_line(s, found, k)];
    let drawn = row()
        .w_full()
        .min_h(ROW_MIN_HEIGHT)
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_center()
        .child(lines(words.into_iter().flatten()).grow(1.0).shrink())
        .child(install::action(s, found, k));
    opens(s, drawn, key, found, k)
}

/// Why no result shows: nothing matches the search, with Clear search.
fn no_match(typed: &str, k: &Kit) -> El {
    let clear = Button::new("Clear search")
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .on_press(|s: &mut State| {
            if let Some(page) = page(s) {
                page.clear();
            }
        })
        .build(k)
        .key("explore-clear-search");
    let title = format!("No skills match \"{typed}\"");
    EmptyState::icon("explore-no-match", &SEARCH, title)
        .action(clear)
        .build(k)
}

/// The quiet line under the results while skills.sh is asked, or when it failed.
fn skills_sh_line(remote: &Remote, k: &Kit) -> Option<El> {
    match remote {
        Remote::Searching => {
            let key = "explore-skills-sh-searching";
            Some(working_notice(key, "Searching skills.sh", k))
        }
        Remote::Unavailable => {
            let (key, line) = ("explore-skills-sh-unavailable", "skills.sh unavailable");
            Some(glyph_notice(key, &CLOUD, style::CAPTION, line, k))
        }
        Remote::Idle | Remote::Results(_) | Remote::NeedsConnection => None,
    }
}

/// What the skills.sh chip shows instead of results: a search to type, or a connection.
fn nothing_asked(remote: &Remote, search: &str, k: &Kit) -> Option<El> {
    let (key, title, art) = match remote {
        _ if search.is_empty() => (
            "explore-skills-sh-search",
            "Search to find skills on skills.sh",
            &GLOBE,
        ),
        Remote::NeedsConnection => (
            "explore-skills-sh-offline",
            "skills.sh needs a connection",
            &CLOUD,
        ),
        Remote::Idle | Remote::Searching | Remote::Results(_) | Remote::Unavailable => {
            return None;
        }
    };
    Some(EmptyState::icon(key, art, title).build(k))
}
