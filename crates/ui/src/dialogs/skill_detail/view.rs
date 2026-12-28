//! The dialog's frame: the skill's name, Install, and Close in the header, which stays put; under
//! it, two columns that scroll as one. The wide one reads the description, a failed install's
//! error line, then SKILL.md as the dialog's page, or why it is not shown; the sidebar holds the
//! About, Files, and Details cards.

use super::{SkillDetail, about};
use crate::dialogs::close;
use crate::git_setup;
use crate::pages::explore::cards::skeleton_line;
use crate::pages::explore::query::{Found, not_found, preview_state};
use crate::pages::explore::{git_missing, install};
use crate::state::State;
use rune::{El, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog, Kit};
use skillbinder_design::dialog::window_sized;
use skillbinder_design::explore::{DETAIL_COLUMN_GAP, DETAIL_GAP, DETAIL_SIDEBAR, SKELETON_LINE};
use skillbinder_design::icons::GIT_BRANCH;
use skillbinder_design::markdown::{untrusted_markdown, without_frontmatter};
use skillbinder_design::notice::{danger_notice, glyph_notice};
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{PreviewState, Resolution};

/// The skeleton lines standing in for SKILL.md, each a share of the page's width, none for the
/// blank one between paragraphs.
const SKELETON_TEXT: [Option<(i32, i32)>; 8] = [
    Some((1, 2)),
    Some((9, 10)),
    Some((4, 5)),
    Some((2, 3)),
    None,
    Some((2, 5)),
    Some((9, 10)),
    Some((3, 4)),
];

/// What the dialog's page reads.
enum Reading<'a> {
    Loading,
    SkillFile(&'a str),
    /// The source could not be fetched or read.
    Failed,
    /// The repository has no folder for the skill.
    Missing,
    NeedsGit,
}

/// The open dialog in a window `window` wide and tall.
pub(in crate::dialogs) fn view(
    s: &State,
    detail: &SkillDetail,
    window: (f32, f32),
    k: &Kit,
    layer: &mut Vec<El>,
) {
    let found = detail.offer.found();
    let preview = match found {
        Found::Skill(skill) => preview_state(&s.snapshot, skill),
        Found::Result(_) => None,
    };
    let reading = reading(s, found, preview);
    // No file list stands in for a folder that was not found.
    let listed = !matches!(reading, Reading::Failed | Reading::Missing);
    let files = listed.then(|| about::files_card(s, preview, k)).flatten();
    let details = match preview {
        Some(PreviewState::Loaded(preview)) => about::details(preview, k),
        _ => None,
    };
    let sidebar = col()
        .key("explore-detail-side")
        .w(DETAIL_SIDEBAR)
        .gap(DETAIL_GAP)
        .child(about::about(s, found, k))
        .children(files)
        .children(details);
    let columns = row()
        .w_full()
        .items_start()
        .gap(DETAIL_COLUMN_GAP)
        .child(page(s, found, reading, k))
        .child(sidebar);
    let (width, height) = window_sized(window);
    Dialog::new("skill-detail", found.name())
        .open(true)
        .width(width)
        .height(height)
        .body_padded(true)
        .body_scrollable(true)
        .header_action(install::action(s, found, k))
        .on_close(close)
        .focus_return(detail.opener.as_str())
        .child(columns)
        .build(k, layer);
}

fn reading<'a>(s: &State, found: Found, preview: Option<&'a PreviewState>) -> Reading<'a> {
    if git_missing(s) {
        return Reading::NeedsGit;
    }
    if let Found::Result(_) = found {
        return match s.snapshot.explore.resolutions.get(&found.key()) {
            Some(Resolution::Failed) => Reading::Failed,
            Some(Resolution::NotFound) => Reading::Missing,
            Some(Resolution::Resolving | Resolution::Resolved(_)) | None => Reading::Loading,
        };
    }
    match preview {
        Some(PreviewState::Loaded(preview)) => Reading::SkillFile(&preview.skill_md),
        Some(PreviewState::Failed) => Reading::Failed,
        Some(PreviewState::NotFound) => Reading::Missing,
        Some(PreviewState::NeedsGit) => Reading::NeedsGit,
        Some(PreviewState::Loading) | None => Reading::Loading,
    }
}

/// The wide column: the description, a failed install's error line, then what `reading` says.
fn page(s: &State, found: Found, reading: Reading, k: &Kit) -> El {
    let about = match found {
        Found::Skill(skill) => skill.description.as_str(),
        Found::Result(_) => "",
    };
    let about = (!about.is_empty()).then(|| {
        text(about)
            .key("explore-detail-description")
            .font(style::BODY_SM)
            .color(k.c.text_muted)
            .wrap()
    });
    // The page itself says that the folder is missing.
    let missing = matches!(reading, Reading::Missing);
    let error = (!missing).then(|| install::error_line(s, found, k));
    let lead: Vec<El> = about.into_iter().chain(error.flatten()).collect();
    let lead = (!lead.is_empty()).then(|| col().w_full().gap(space::SM).children(lead));
    let reading = match reading {
        Reading::Loading => loading(k),
        Reading::SkillFile(source) => {
            let source = without_frontmatter(source);
            untrusted_markdown::<State>("explore-detail-skill-md", source, k)
        }
        Reading::Failed => failed(k),
        Reading::Missing => danger_notice("explore-detail-not-found", not_found(found.url()), k),
        Reading::NeedsGit => needs_git(s, k),
    };
    col()
        .key("explore-detail-page")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(DETAIL_GAP)
        .children(lead)
        .child(reading)
}

/// Skeleton lines standing in for SKILL.md while it loads.
fn loading(k: &Kit) -> El {
    let lines = SKELETON_TEXT.map(|share| match share {
        Some(share) => skeleton_line(share, k),
        None => el().h(SKELETON_LINE),
    });
    col()
        .key("explore-detail-loading")
        .role("status")
        .label("Loading SKILL.md")
        .w_full()
        .gap(space::SM)
        .children(lines)
}

/// "Couldn't load SKILL.md" with Retry.
fn failed(k: &Kit) -> El {
    let retry = Button::new("Retry")
        .variant(ButtonVariant::Outline)
        .control_size(ControlSize::Small)
        .on_press(super::retry)
        .build(k)
        .key("explore-detail-retry");
    let line = "Couldn't load SKILL.md";
    beside(danger_notice("explore-detail-failed", line, k), retry)
}

/// "Preview needs Git" with the app's Install Git action, in place of SKILL.md and the files.
fn needs_git(s: &State, k: &Kit) -> El {
    let (key, line) = ("explore-detail-needs-git", "Preview needs Git");
    let line = glyph_notice(key, &GIT_BRANCH, style::CAPTION, line, k);
    beside(
        line,
        git_setup::line_button(s, "explore-detail-install-git", k),
    )
}

fn beside(line: El, button: El) -> El {
    row()
        .gap(space::MD)
        .items_center()
        .child(line)
        .child(button)
}
