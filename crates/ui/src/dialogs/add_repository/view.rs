//! The dialog's frame: the URL field, the line saying where it stands, and the slugs found.

use super::{AddRepository, Lookup, add, edited, entered, open_in};
use crate::dialogs::{close, footer};
use crate::git_setup;
use crate::pages::explore::git_missing;
use crate::pages::explore::query::repository_glyph;
use crate::state::State;
use rune::{El, ScrollSpec, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, Spinner, TextInput};
use skillbinder_design::explore::FOUND_ROW;
use skillbinder_design::icons::GIT_BRANCH;
use skillbinder_design::notice::{glyph_notice, page_notice, quiet_notice, working_notice};
use skillbinder_design::status_glyph::Status;
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::{RepositoryProblem, owner_repo};

const NEEDS_GIT: &str = "Adding a repository needs Git";
/// How many found slugs show before their list scrolls.
const FOUND_SHOWN: usize = 5;

pub(in crate::dialogs) fn view(s: &State, dialog: &AddRepository, k: &Kit, layer: &mut Vec<El>) {
    let adding = matches!(dialog.lookup, Lookup::Adding(..));
    let found = matches!(dialog.lookup, Lookup::Found(_));
    let field = TextInput::new(&dialog.url)
        .placeholder("Git URL (HTTPS or SSH)")
        .label("Repository URL")
        .text_style(style::MONO_SM)
        .width(None)
        .disabled(git_missing(s) || adding)
        .on_edit_opt(|s: &mut State| open_in(s.window.as_mut()).map(|dialog| &mut dialog.url))
        .on_change(edited)
        .on_submit(|s: &mut State, _| entered(s))
        .build(k)
        .key("add-repository-url");
    let body = col()
        .w_full()
        .gap(space::MD)
        .child(field)
        .children(status(s, dialog, k));
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .on_press(close)
        .build(k)
        .key("add-repository-cancel");
    let (label, variant) = match (adding, found) {
        (true, _) => ("Adding", ButtonVariant::Loading),
        (false, true) => ("Add", ButtonVariant::Submit),
        (false, false) => ("Add", ButtonVariant::Neutral),
    };
    let mut confirm = Button::new(label)
        .variant(variant)
        .aria_disabled(!found || git_missing(s))
        .on_press(add);
    if adding {
        confirm = confirm.leading(Spinner::new().build(k));
    }
    let confirm = confirm.build(k).key("add-repository-confirm");
    Dialog::new("add-repository", "Add repository")
        .open(true)
        .fit()
        .body_padded(true)
        .on_close(close)
        .focus_return(dialog.opener)
        .child(body)
        .footer(footer(cancel, confirm))
        .build(k, layer);
}

/// The line under the field, and the slugs found under it.
fn status(s: &State, dialog: &AddRepository, k: &Kit) -> Vec<El> {
    if git_missing(s) {
        let key = "add-repository-needs-git";
        let line = glyph_notice(key, &GIT_BRANCH, style::BODY_SM, NEEDS_GIT, k);
        let install = git_setup::line_button(s, "add-repository-install-git", k);
        let line = row().gap(space::MD).items_center().child(line);
        return vec![line.child(install)];
    }
    let name = owner_repo(dialog.url());
    match &dialog.lookup {
        Lookup::Idle(_) => Vec::new(),
        Lookup::Listing(_) => vec![working_notice("add-repository-listing", "Listing…", k)],
        Lookup::Found(slugs) | Lookup::Adding(_, slugs) => {
            let art = icon(repository_glyph(dialog.url()), glyph::SM);
            let count = text(format!("{name} · {} skills", slugs.len()))
                .key("add-repository-count")
                .font(style::LABEL_SM)
                .color(k.c.text_base);
            let head = row()
                .gap(space::SM)
                .items_center()
                .child(art.color(k.c.text_base).a11y_hidden())
                .child(count);
            vec![head, found_list(slugs, k)]
        }
        Lookup::Problem(problem) => vec![problem_line(problem, &name, k)],
    }
}

fn problem_line(problem: &RepositoryProblem, name: &str, k: &Kit) -> El {
    let key = "add-repository-problem";
    let danger = |line: &str| page_notice(key, Status::Danger, line, k);
    match problem {
        RepositoryProblem::NotGitUrl => quiet_notice(key, "Not a Git URL", k),
        RepositoryProblem::Unreachable => {
            danger("Couldn't reach this repository. Check the URL and your Git access.")
        }
        RepositoryProblem::NoSkills => quiet_notice(key, "No skills found", k),
        RepositoryProblem::AlreadyAdded => quiet_notice(key, format!("{name} is already added"), k),
        // The app found Git when the dialog opened and lost it since.
        RepositoryProblem::NeedsGit => quiet_notice(key, NEEDS_GIT, k),
        RepositoryProblem::Failed(error) => danger(&error.message),
    }
}

/// The slugs found, one mono line each on a flat card, scrolling past [`FOUND_SHOWN`].
fn found_list(slugs: &[String], k: &Kit) -> El {
    let lines = slugs.iter().map(|slug| {
        let slug = text(slug.as_str())
            .font(style::MONO_SM)
            .color(k.c.text_base)
            .truncate()
            .min_w(0.0);
        row()
            .w_full()
            .h(FOUND_ROW)
            .px(space::MD)
            .items_center()
            .child(slug)
    });
    col()
        .key("add-repository-found")
        .role("list")
        .label("Skills found")
        .w_full()
        .h(FOUND_ROW * slugs.len().min(FOUND_SHOWN) as f32)
        .radius(radius::LG)
        .clip_rounded(radius::LG)
        .border(1.0, k.c.border_base)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(space::XL)
        .children(lines)
}
