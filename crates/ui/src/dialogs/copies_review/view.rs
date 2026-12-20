//! How the review list draws: Kit's dialog titled `<n> need attention`, the copies in a bordered
//! list, and Done. Each row names the slug and `→ <place>`, the reason after the warning glyph,
//! and the row's answers or, once settled, a muted check and what was done.

use super::{Answer, Choice, Item, Review, Row, answer, attention_label, library_copies};
use crate::dialogs::close;
use crate::pages::import::review::place_name;
use crate::state::State;
use rune::{El, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog, Kit, ListRow};
use skillbinder_design::icons::{ALERT_CIRCLE, TICK};
use skillbinder_design::progress::REVIEW_WIDTH;
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::ManagedCopy;

/// The review list in Kit's dialog. Done, the close button, Escape and a click outside close
/// it, also while an answer is being carried out.
pub(crate) fn view(s: &State, review: &Review, k: &Kit, layer: &mut Vec<El>) {
    let copies = library_copies(&s.snapshot);
    let rows = review.items.iter().enumerate().map(|(index, listed)| {
        let shown = review.row(&listed.0, copies);
        review_row(s, index, listed, shown, k)
    });
    let list = col()
        .key("copies-review-list")
        .w_full()
        .radius(radius::LG)
        .border(1.0, k.c.border_weak)
        .children(rows);
    let footer = row().w_full().padding(space::XL).justify_end().child(
        Button::new("Done")
            .variant(ButtonVariant::Neutral)
            .on_press(close)
            .build(k)
            .key("copies-review-done"),
    );
    Dialog::new("copies-review", attention_label(review.len()))
        .open(true)
        .fit()
        .width(REVIEW_WIDTH)
        .click_outside(true)
        .on_close(close)
        .child(list)
        .footer(footer)
        .build(k, layer);
}

/// One copy: slug and place, why it needs the user, and its answers or how it settled. An
/// answered row keeps the reason it was listed for.
fn review_row(
    s: &State,
    index: usize,
    (item, listed): &(Item, &'static str),
    shown: Row,
    k: &Kit,
) -> El {
    let snapshot = &s.snapshot;
    let place = place_name(
        &item.0,
        &snapshot.agents,
        &snapshot.workspaces,
        &snapshot.home,
    );
    let reason = match &shown {
        Row::Ask(choice, _) => choice.reason,
        Row::Settled(_) => listed,
    };
    let (slug, muted, warning) = (item.1.to_string(), k.c.text_muted, k.c.warning.fg);
    let title = slug.clone();
    let lines = move |font, ink| {
        let named = row()
            .gap(space::SM)
            .items_center()
            .min_w(0.0)
            .child(
                text(title)
                    .key(format!("copies-review-slug-{index}"))
                    .font(font)
                    .color(ink),
            )
            .child(
                text(format!("→ {place}"))
                    .key(format!("copies-review-place-{index}"))
                    .font(style::BODY_SM)
                    .color(muted)
                    .truncate()
                    .min_w(0.0),
            );
        let why = row()
            .gap(space::XS)
            .items_center()
            .child(icon(&ALERT_CIRCLE, glyph::SM).color(warning))
            .child(
                text(reason)
                    .key(format!("copies-review-reason-{index}"))
                    .font(style::CAPTION)
                    .color(warning),
            );
        col().min_w(0.0).gap(space::XXS).child(named).child(why)
    };
    let end = match shown {
        Row::Ask(choice, copy) => answers(index, choice, &copy, k),
        Row::Settled(word) => row()
            .gap(space::XS)
            .items_center()
            .child(icon(&TICK, glyph::SM).color(muted))
            .child(
                text(word)
                    .key(format!("copies-review-settled-{index}"))
                    .font(style::CAPTION)
                    .color(muted),
            ),
    };
    ListRow::new(slug)
        .key(format!("copies-review-row-{index}"))
        .title_with(lines)
        .trailing(end)
        .build(k)
}

/// The row's two answers.
fn answers(index: usize, choice: Choice, copy: &ManagedCopy, k: &Kit) -> El {
    let button = |key: &str, given: Answer, variant| {
        let copy = copy.clone();
        Button::new(given.label())
            .variant(variant)
            .control_size(ControlSize::Small)
            .on_press(move |s: &mut State| answer(s, given, &copy))
            .build(k)
            .key(format!("copies-review-{key}-{index}"))
    };
    row()
        .gap(space::MD)
        .items_center()
        .child(button("yes", choice.yes, ButtonVariant::Submit))
        .child(button("no", choice.no, ButtonVariant::Neutral))
}
