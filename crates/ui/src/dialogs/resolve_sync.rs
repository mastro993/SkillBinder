//! Resolve… (Y9): for each skill changed on both sides, this device's version or the remote's as
//! two select tiles, each with why and when it changed. Sync stays inactive until every skill has
//! a choice; it closes the dialog and merges with them (ADR 0039). The page keeps the choices, so
//! closing the dialog loses none.

use super::{DialogState, close, footer};
use crate::pages::sync::{choose, copy, inactive, synchronize};
use crate::state::State;
use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::dialog::CONFIRM_WIDTH;
use skillbinder_design::select_tile::SelectTile;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::{Conflict, Side, SyncAction};

pub(crate) struct ResolveSync {
    /// The button that opened it, which takes the focus back once it closes.
    opener: &'static str,
}

/// Opens Resolve…, unless anything blocks a Sync, from the button keyed `opener`.
pub(crate) fn open(s: &mut State, opener: &'static str) {
    if inactive(s) {
        return;
    }
    if let Some(window) = &mut s.window {
        window.dialog = DialogState::ResolveSync(ResolveSync { opener });
    }
}

/// Whether every skill has a side.
fn resolved(s: &State) -> bool {
    let window = s.window.as_ref();
    window.is_some_and(|window| window.pages.sync.resolved(&s.snapshot))
}

pub(super) fn view(s: &State, dialog: &ResolveSync, k: &Kit, layer: &mut Vec<El>) {
    let conflicts = &s.snapshot.sync.conflicts;
    let device = conflicts.first().and_then(|c| c.remote.device.as_deref());
    let intro = copy::resolve_intro(device.unwrap_or("the remote"), conflicts.len());
    let intro = text(intro)
        .key("sync-resolve-intro")
        .font(style::BODY_SM)
        .color(k.c.text_base)
        .wrap();
    let others = copy::one_sided(&s.snapshot.sync);
    let others = (others > 0).then(|| {
        text(copy::merge_on_their_own(others))
            .key("sync-resolve-others")
            .font(style::CAPTION)
            .color(k.c.text_muted)
            .wrap()
    });
    let body = col()
        .w_full()
        .gap(space::LG)
        .child(intro)
        .children(conflicts.iter().map(|conflict| choice(s, conflict, k)))
        .children(others);
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Neutral)
        .on_press(close)
        .build(k)
        .key("sync-resolve-cancel");
    let sync = Button::new("Sync")
        .variant(ButtonVariant::Submit)
        .aria_disabled(!resolved(s) || inactive(s))
        .on_press(confirm)
        .build(k)
        .key("sync-resolve-confirm");
    Dialog::new("sync-resolve", "Resolve changes on both sides")
        .open(true)
        .fit()
        .width(CONFIRM_WIDTH)
        .body_padded(true)
        .body_scrollable(true)
        .on_close(close)
        .focus_return(dialog.opener)
        .child(body)
        .footer(footer(cancel, sync))
        .build(k, layer);
}

/// A skill changed on both sides: its slug over a tile per side, as tall as the taller one.
fn choice(s: &State, conflict: &Conflict, k: &Kit) -> El {
    let slug = conflict.slug.as_str();
    let window = s.window.as_ref();
    let chosen = window.and_then(|window| window.pages.sync.choice(slug));
    let now = chrono::Utc::now();
    let tile = |side: Side| {
        let version = match side {
            Side::Local => &conflict.local,
            Side::Remote => &conflict.remote,
        };
        let (name, detail) = copy::side_card(side, version, &s.snapshot.sync.device, now);
        let key = format!("sync-resolve-{slug}-{}", side.word());
        let line = text(detail.as_str())
            .key(format!("{key}-detail"))
            .font(style::CAPTION)
            .color(k.c.text_muted)
            .wrap();
        let picked = slug.to_owned();
        SelectTile::radio(key, name, chosen == Some(side))
            .detail(line, detail)
            .on_select(move |s: &mut State| choose(s, &picked, side))
            .build(k)
    };
    let name = text(slug)
        .key(format!("sync-resolve-slug-{slug}"))
        .font(style::LABEL_MD)
        .color(k.c.text_base);
    let tiles = row()
        .role("radiogroup")
        .label(slug)
        .w_full()
        .gap(space::SM)
        .child(tile(Side::Local))
        .child(tile(Side::Remote));
    col().w_full().gap(space::SM).child(name).child(tiles)
}

/// Sync, once every skill has a side: the dialog closes and the page shows it run.
fn confirm(s: &mut State) {
    if resolved(s) && synchronize(s, SyncAction::Sync, |_, _| {}) {
        close(s);
    }
}
