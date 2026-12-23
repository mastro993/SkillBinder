//! The review's frame, at the Import skills dialog's size: the fetching line (R7); the source and
//! summary, any drift and moved notices, and the changes (R2 to R5, R8, R9); or why there are
//! none, with Retry when it can help (R10). The footer says nothing changes yet, then has Cancel
//! and Update (R6, R11).

use super::{Failure, Phase, UpdateReview, retry, update};
use crate::dialogs::close;
use crate::pages::explore::query::repository_glyph;
use crate::state::State;
use rune::{El, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog, Kit, Spinner};
use skillbinder_design::dialog::window_sized;
use skillbinder_design::diff_view::{diff_view, figures};
use skillbinder_design::notice::{danger_notice, page_notice};
use skillbinder_design::status_glyph::Status;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{Moved, SkillId, UpdateReview as Review};

/// The open review in a window `window` wide and tall.
pub(in crate::dialogs) fn view(
    s: &State,
    dialog: &UpdateReview,
    window: (f32, f32),
    k: &Kit,
    layer: &mut Vec<El>,
) {
    let (width, height) = window_sized(window);
    let id = &dialog.id;
    let body = match &dialog.phase {
        Phase::Fetching(_) => centered(
            row()
                .gap(space::SM)
                .items_center()
                .child(Spinner::new().build(k))
                .child(muted(format!("Fetching {id} from its source…"), k))
                .key("update-review-fetching"),
        ),
        Phase::Failed(failure) => centered(failed(failure, k)),
        Phase::Ready { review, moved, .. } => col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(space::XL)
            .pb(space::XL)
            .gap(space::LG)
            .child(summary(review, k))
            .children(
                review
                    .drift_note()
                    .map(|note| page_notice("update-review-drifted", Status::Warning, note, k)),
            )
            .children(moved.map(|moved| {
                let note = moved_text(id, moved);
                page_notice("update-review-moved", Status::Info, note, k)
            }))
            .child(diff_view("update-review-files", s, k)),
    };
    Dialog::new("update-review", format!("Update {id}"))
        .open(true)
        .width(width)
        .height(height)
        .close_disabled(dialog.updating())
        .on_close(close)
        .focus_return(dialog.opener.clone())
        .child(body)
        .footer(footer(s, dialog, k))
        .build(k, layer);
}

fn muted(line: impl Into<String>, k: &Kit) -> El {
    text(line.into()).font(style::BODY_MD).color(k.c.text_muted)
}

/// `content` in the middle of the dialog's body.
fn centered(content: El) -> El {
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(space::XL)
        .center()
        .child(content)
}

fn failed(failure: &Failure, k: &Kit) -> El {
    let retry = failure.retry.then(|| {
        Button::new("Retry")
            .control_size(ControlSize::Small)
            .on_press(retry)
            .build(k)
            .key("update-review-retry")
    });
    row()
        .gap(space::MD)
        .items_center()
        .child(danger_notice("update-review-failed", &failure.message, k))
        .children(retry)
}

/// The source's repository glyph, its repository and folder, then how many files change and the
/// lines added and removed (R2).
fn summary(review: &Review, k: &Kit) -> El {
    let (added, removed) = review.totals();
    let files = match review.files.len() {
        1 => "1 file changed".to_owned(),
        count => format!("{count} files changed"),
    };
    let detail = |line: String| text(line).font(style::BODY_SM).color(k.c.text_muted);
    row()
        .key("update-review-summary")
        .w_full()
        .gap(space::SM)
        .items_center()
        .child(icon(repository_glyph(&review.source.url), glyph::SM).color(k.c.icon_muted))
        .child(
            text(review.source.place())
                .font(style::MONO_SM)
                .color(k.c.text_muted)
                .truncate()
                .min_w(0.0),
        )
        .child(detail(format!("· {files} ·")))
        .child(figures(added as usize, removed as usize, k))
}

/// Why the changes shown replaced the reviewed ones (R9).
fn moved_text(id: &SkillId, moved: Moved) -> String {
    match moved {
        Moved::Source => format!(
            "{id}'s source changed while you were reviewing. These are its newest changes; \
             review them, then update."
        ),
        Moved::Library => format!(
            "{id} changed in your library while you were reviewing. These are the changes now; \
             review them, then update."
        ),
    }
}

/// "Nothing changes until you update.", then Cancel and Update (R6), which works only on shown
/// changes and while nothing else runs, and shows a spinner and "Updating…" while it does.
fn footer(s: &State, dialog: &UpdateReview, k: &Kit) -> El {
    let updating = dialog.updating();
    let (label, variant) = match updating {
        true => ("Updating…", ButtonVariant::Loading),
        false => ("Update", ButtonVariant::Submit),
    };
    let ready = matches!(dialog.phase, Phase::Ready { .. });
    let mut apply = Button::new(label)
        .variant(variant)
        .aria_disabled(!ready || s.gate.refuses_update_all(&s.snapshot))
        .on_press(update);
    if updating {
        apply = apply.leading(Spinner::new().build(k).key("update-review-updating"));
    }
    row()
        .w_full()
        .gap(space::MD)
        .items_center()
        .child(muted("Nothing changes until you update.", k).key("update-review-note"))
        .child(el().grow(1.0))
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Neutral)
                .aria_disabled(updating)
                .on_press(close)
                .build(k)
                .key("update-review-cancel"),
        )
        .child(apply.build(k).key("update-review-update"))
}
