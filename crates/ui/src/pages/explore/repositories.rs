//! Your repositories on Explore (R1 to R5): a section whose header ends with Add repository, and a
//! card with a row per repository: its glyph, `owner/repo`, its skill count and URL, Install all,
//! and Remove. With none, the card holds an empty state whose Add repository is the only one. A
//! row expands in place to its skills, each with its own Install, opening its detail dialog.
//! Install all installs one skill after another, shows "Installing 3 of 14", and ends with one
//! summary line and one toast.

use super::cards::{caption, pressable, skill_count};
use super::query::{failures, installable, repository_glyph, summary, toast};
use super::sections::section;
use super::{ExplorePage, git_missing, install, page, results};
use crate::dialogs::{add_repository, remove_repository};
use crate::state::{State, WindowState};
use crate::{short_work, toasts};
use rune::{El, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Spinner};
use skillbinder_design::card_list::card_list;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::explore::{REPOSITORY_INDENT, REPOSITORY_TILE};
use skillbinder_design::icons::{ARROW_DOWN, ARROW_RIGHT, DELETE, GIT_BRANCH, PLUS, TICK};
use skillbinder_design::library::{ROW_GAP, ROW_MIN_HEIGHT, ROW_PADDING_X, ROW_PADDING_Y};
use skillbinder_design::notice::{danger_notice, glyph_notice};
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::{AppResult, InstallAllOutcome, Repository, RepositoryId, owner_repo};

/// Digits of one width, so "Installing 3 of 14" keeps its place as it counts.
const TABULAR: &str = "'tnum' 1";

/// The keys of Add repository: in the section's header, and with none in the empty state.
pub(crate) const ADD: &str = "explore-add-repository";
pub(crate) const ADD_FIRST: &str = "explore-add-first-repository";

/// Your repositories: the header with Add repository, then a row per repository; or, with none,
/// the bare header over "No repositories yet" with Add repository.
pub(super) fn view(s: &State, shown: &ExplorePage, k: &Kit) -> El {
    let repositories = &s.snapshot.explore.repositories;
    let rows: Vec<El> = repositories
        .iter()
        .flat_map(|repository| rows(s, shown, repository, k))
        .collect();
    let add = |key: &'static str, variant: ButtonVariant| {
        Button::new("Add repository")
            .variant(variant)
            .control_size(ControlSize::Small)
            .icon(&PLUS)
            .on_press(move |s: &mut State, tx: &mut rune::Tx| add_repository::open(s, key, tx))
            .build(k)
            .key(key)
    };
    let (action, card) = match rows.is_empty() {
        true => {
            let first = add(ADD_FIRST, ButtonVariant::Submit);
            let title = "No repositories yet";
            let empty = EmptyState::icon("explore-repositories-empty", &GIT_BRANCH, title)
                .description("Add a Git repository to browse and install its skills.")
                .action(first);
            (None, card_list([empty.build(k)], k))
        }
        false => {
            let more = add(ADD, ButtonVariant::Ghost);
            (Some(more), card_list(rows, k))
        }
    };
    let (key, name) = ("explore-repositories", "Your repositories");
    section(key, &GIT_BRANCH, name, action, card, k)
}

/// A repository's glyph on a muted tile.
pub(super) fn tile(url: &str, k: &Kit) -> El {
    let art = icon(repository_glyph(url), glyph::SM).color(k.c.text_base);
    row()
        .size(REPOSITORY_TILE, REPOSITORY_TILE)
        .center()
        .radius(radius::SM)
        .fill(k.c.hover)
        .child(art.a11y_hidden())
}

/// A repository's URL in mono, cut short where the row is too narrow.
pub(super) fn url_line(url: &str, k: &Kit) -> El {
    text(url)
        .font(style::MONO_SM)
        .color(k.c.text_muted)
        .truncate()
        .shrink()
        .min_w(0.0)
}

/// `repository`'s row, then its skills' rows while it is expanded.
fn rows(s: &State, shown: &ExplorePage, repository: &Repository, k: &Kit) -> Vec<El> {
    let id = &repository.id;
    let name = owner_repo(&repository.url);
    let open = shown.expanded.contains(id);
    let chevron = match open {
        true => &ARROW_DOWN,
        false => &ARROW_RIGHT,
    };
    let title = row()
        .min_w(0.0)
        .gap(space::XS)
        .items_center()
        .child(
            text(name.as_str())
                .font(style::TITLE_SM)
                .color(k.c.text_base)
                .truncate()
                .shrink()
                .min_w(0.0),
        )
        .child(icon(chevron, glyph::SM).color(k.c.text_muted).a11y_hidden());
    let subtitle = row()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(caption(skill_count(repository.skills.len()), k))
        .child(url_line(&repository.url, k));
    let words = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::XXS)
        .child(title)
        .child(subtitle);
    let remove_key = format!("explore-remove-repository-{id}");
    let (removed, opener) = (repository.clone(), remove_key.clone());
    let remove = IconButton::new(&DELETE)
        .variant(IconButtonVariant::Ghost)
        .label(format!("Remove {name}"))
        .help("Remove")
        .on_press(move |s: &mut State| remove_repository::ask(s, removed.clone(), opener.clone()))
        .build(k)
        .key(remove_key);
    let drawn = row()
        .w_full()
        .min_h(ROW_MIN_HEIGHT)
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_center()
        .child(tile(&repository.url, k))
        .child(words)
        .child(install_all_control(s, shown, repository, k))
        .child(remove);
    let toggled = id.clone();
    let toggle = move |s: &mut State| {
        if let Some(page) = page(s)
            && !page.expanded.remove(&toggled)
        {
            page.expanded.insert(toggled.clone());
        }
    };
    let head = pressable(drawn, format!("explore-repository-{id}"), &name, toggle)
        .expanded(open)
        .hover_fill(k.c.hover);
    let skills = repository.skills.iter().filter(|_| open);
    // The indent lines the skills' names up with the repository's.
    let indent = REPOSITORY_INDENT - ROW_PADDING_X;
    let skills = skills.map(|skill| results::listed(s, skill, k).pl(ROW_PADDING_X + indent));
    [head].into_iter().chain(skills).collect()
}

/// Install all's place on a repository's row or scope header: "Installing 3 of 14" while it runs;
/// otherwise the last run's summary, if any, then "Install all (N)" while N skills are not in
/// library.
pub(super) fn install_all_control(
    s: &State,
    shown: &ExplorePage,
    repository: &Repository,
    k: &Kit,
) -> El {
    let id = &repository.id;
    if let Some(progress) = s.snapshot.explore.install_all.get(id) {
        let at = (progress.done + 1).min(progress.total);
        let line = text(format!("Installing {at} of {}", progress.total))
            .key(format!("explore-install-all-progress-{id}"))
            .font(style::CAPTION.features(TABULAR))
            .color(k.c.text_muted)
            .role("status");
        let spinner = Spinner::new().size(glyph::SM).build(k).a11y_hidden();
        let progress = row().gap(space::XS).items_center();
        return progress.child(spinner).child(line);
    }
    let summary = shown.summaries.get(id).map(|outcome| {
        let key = format!("explore-install-all-summary-{id}");
        let line = summary(outcome);
        match outcome.failed.is_empty() {
            true => glyph_notice(key, &TICK, style::CAPTION, line, k),
            false => el()
                .key(format!("explore-install-all-failures-{id}"))
                .child(danger_notice(key, line, k))
                .help(failures(repository, outcome)),
        }
    });
    let left = installable(&s.snapshot, repository);
    let button = (left > 0).then(|| install_all_button(s, shown, id, left, k));
    row()
        .gap(space::MD)
        .items_center()
        .children(summary)
        .children(button)
}

/// "Install all (N)" for the `left` skills, its spinner on from the press until the engine shows
/// the run.
fn install_all_button(
    s: &State,
    shown: &ExplorePage,
    id: &RepositoryId,
    left: usize,
    k: &Kit,
) -> El {
    let button = Button::new(format!("Install all ({left})")).control_size(ControlSize::Small);
    let button = if git_missing(s) {
        button
            .variant(ButtonVariant::Outline)
            .aria_disabled(true)
            .help(install::NEEDS_GIT)
    } else if shown.starting.contains(id) {
        button
            .variant(ButtonVariant::Loading)
            .aria_disabled(true)
            .leading(Spinner::new().size(glyph::SM).build(k))
    } else {
        let id = id.clone();
        button
            .variant(ButtonVariant::Outline)
            .on_press(move |s: &mut State| install_all(s, id.clone()))
    };
    button.build(k).key(format!("explore-install-all-{id}"))
}

/// Installs repository `id`'s skills not in library, one after another, while the page stays
/// usable. A press while one starts or runs does nothing.
fn install_all(s: &mut State, id: RepositoryId) {
    let Some(page) = page(s) else {
        return;
    };
    if !page.starting.insert(id.clone()) {
        return;
    }
    page.summaries.remove(&id);
    let client = s.svc.client.clone();
    let installing = id.clone();
    let installs = async move { client.install_all(installing).await };
    short_work::ask(s, installs, move |s, outcome, _| {
        installed_all(s, id, outcome);
    });
}

/// Install all of repository `id` ended: its row keeps the summary, and one toast says how it went,
/// with Show in Library on the first skill that landed, if one did.
pub(super) fn installed_all(
    s: &mut State,
    id: RepositoryId,
    outcome: AppResult<InstallAllOutcome>,
) {
    let Some(window) = &mut s.window else {
        return;
    };
    window.pages.explore.starting.remove(&id);
    match outcome {
        Ok(outcome) => {
            match outcome.installed.first() {
                Some(first) => toasts::offer_library(window, toast(&outcome), first.clone()),
                None if outcome.failed.is_empty() => {}
                None => toasts::fail(window, toast(&outcome)),
            }
            window.pages.explore.summaries.insert(id, outcome);
        }
        Err(error) => window.error = Some(error),
    }
}

/// `repository` was added: its row shows expanded.
pub(crate) fn added(window: &mut WindowState, repository: &Repository) {
    let expanded = &mut window.pages.explore.expanded;
    expanded.insert(repository.id.clone());
}
