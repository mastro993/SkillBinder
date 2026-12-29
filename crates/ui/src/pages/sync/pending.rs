//! Not synced yet (Y5): what a Push sends, under this device, and what a Pull brings, under the
//! devices that changed it, each skill with its kind and why, and this device's with Discard. A
//! skill changed on both sides is tagged, and the remote's row says which side was chosen.
//! Hidden while nothing waits.

use super::status::tinted;
use super::{SyncPage, copy, inactive};
use crate::dialogs::sync as dialogs;
use crate::state::State;
use rune::{El, col, icon, row, text};
use rune_kit::{Badge, BadgeVariant, Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::card_list::card_list;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{CLOCK, LAPTOP, UNDO};
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::ChangedSkill;

/// The section, while anything waits on either side.
pub(super) fn view(s: &State, page: &SyncPage, k: &Kit) -> Option<El> {
    let sync = &s.snapshot.sync;
    let both = |slug: &str| sync.conflicts.iter().any(|c| c.slug == slug);
    let local = (!sync.local.is_empty()).then(|| {
        let head = device("sync-local-device", Some(&sync.device), true, k);
        let rows = sync.local.iter().map(|skill| {
            let discard = Some(discard(s, skill, k));
            skill_row("sync-local", skill, both(&skill.slug), discard, k)
        });
        group("sync-local", head, "Not pushed".to_owned(), rows, k)
    });
    let incoming = sync.incoming.as_ref().filter(|i| !i.skills.is_empty());
    let incoming = incoming.map(|incoming| {
        let devices = copy::devices(incoming);
        let head = device("sync-incoming-device", devices.as_deref(), false, k);
        let rows = incoming.skills.iter().map(|skill| {
            let slug = &skill.slug;
            let both = both(slug);
            let side = page.choice(slug).filter(|_| both);
            let chosen = side.map(|side| {
                let key = format!("sync-incoming-chosen-{slug}");
                caption(key, copy::chosen(side), k)
            });
            skill_row("sync-incoming", skill, both, chosen, k)
        });
        let end = copy::not_pulled(incoming, chrono::Utc::now());
        group("sync-incoming", head, end, rows, k)
    });
    if local.is_none() && incoming.is_none() {
        return None;
    }
    let card = card_list(local.into_iter().chain(incoming), k).key("sync-pending");
    Some(section("sync-pending-title", "Not synced yet", [card], k))
}

/// A section of the page under `title`, set off from what is above it by the page's gap, then as
/// much again.
pub(super) fn section(key: &str, title: &str, blocks: impl IntoIterator<Item = El>, k: &Kit) -> El {
    let title = text(title)
        .key(key)
        .role("heading")
        .font(style::TITLE_SM)
        .color(k.c.text_base);
    col()
        .w_full()
        .pt(space::MD)
        .gap(space::SM)
        .child(row().px(space::XXS).child(title))
        .children(blocks)
}

/// One side: its device and, at its end, `end`, over its skills' `rows`.
fn group(key: &str, head: El, end: String, rows: impl Iterator<Item = El>, k: &Kit) -> El {
    let head = row()
        .w_full()
        .justify_between()
        .items_center()
        .gap(space::MD)
        .px(space::LG)
        .pt(space::MD)
        .pb(space::XS)
        .child(head)
        .child(caption(format!("{key}-end"), end, k));
    col()
        .key(key)
        .w_full()
        .pb(space::XS)
        .child(head)
        .children(rows)
}

/// A muted caption keyed `key`.
pub(super) fn caption(key: impl Into<String>, line: impl Into<String>, k: &Kit) -> El {
    text(line.into())
        .key(key.into())
        .font(style::CAPTION)
        .color(k.c.text_muted)
}

/// What a change made before device names reads in place of one.
pub(super) const UNNAMED: &str = "Before device names";

/// A device: the laptop glyph and its name in bold, with an outline "This device" tag for `this`
/// one; a change made before device names reads so after a clock glyph.
pub(super) fn device(key: &str, name: Option<&str>, this: bool, k: &Kit) -> El {
    let (art, name) = match name {
        Some(name) => (&LAPTOP, name),
        None => (&CLOCK, UNNAMED),
    };
    let name = text(name)
        .key(key)
        .font(style::LABEL_MD)
        .color(k.c.text_base)
        .truncate()
        .shrink()
        .min_w(0.0);
    let tag = this.then(|| {
        let tone = ChipTone::Outline;
        let label = tone.label("This device", k).key(format!("{key}-tag"));
        chip(tone, [label], k)
    });
    row()
        .shrink()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(icon(art, glyph::SM).color(k.c.text_muted).a11y_hidden())
        .child(name)
        .children(tag)
}

/// A skill: its kind mark, its slug in bold, a "Changed on both" tag if `both` sides changed it,
/// why it changed in muted text, and `end` at its end, which the row's hover can show.
pub(super) fn skill_row(
    group: &str,
    skill: &ChangedSkill,
    both: bool,
    end: Option<El>,
    k: &Kit,
) -> El {
    let slug = skill.slug.as_str();
    let name = text(slug)
        .key(format!("{group}-slug-{slug}"))
        .font(style::LABEL_MD)
        .color(k.c.text_base);
    let tag = both.then(|| {
        Badge::new("Changed on both")
            .variant(BadgeVariant::Warning)
            .build(k)
            .key(format!("{group}-both-{slug}"))
    });
    let why = copy::why(skill).map(|why| {
        caption(format!("{group}-why-{slug}"), why, k)
            .truncate()
            .min_w(0.0)
    });
    line(k)
        .key(format!("{group}-{slug}"))
        .child(mark(group, skill, k))
        .child(name)
        .children(tag)
        .child(col().grow(1.0).shrink().min_w(0.0).children(why))
        .children(end)
}

/// The frame of a skill's or a choice's row, whose hover shows the controls at its end.
pub(super) fn line(k: &Kit) -> El {
    row()
        .w_full()
        .min_h(space::CONTROL_MD)
        .gap(space::MD)
        .px(space::LG)
        .items_center()
        .hover_group()
        .hover_fill(k.c.hover)
}

/// The 16-point kind mark, tinted by the kind and named by its tooltip.
pub(super) fn mark(group: &str, skill: &ChangedSkill, k: &Kit) -> El {
    let (sign, label, tint) = copy::kind(skill.kind);
    let (fill, ink) = tinted(tint, k);
    row()
        .key(format!("{group}-kind-{}", skill.slug))
        .size(glyph::MD, glyph::MD)
        .center()
        .radius(radius::XS)
        .fill(fill)
        .role("image")
        .label(label)
        .help(label)
        .child(text(sign).font(style::MONO_SM).color(ink).a11y_hidden())
}

/// A local row's Discard, which asks first.
fn discard(s: &State, skill: &ChangedSkill, k: &Kit) -> El {
    let key = format!("sync-discard-{}", skill.slug);
    let (asked, opener) = (skill.clone(), key.clone());
    revealed("Discard", format!("Discard {}", skill.slug))
        .variant(ButtonVariant::Ghost)
        .help(copy::discard_tip(skill.kind))
        .aria_disabled(inactive(s))
        .on_press(move |s: &mut State| dialogs::discard(s, asked.clone(), opener.clone()))
        .build(k)
        .key(key)
        .group_opacity(0.0, 1.0)
}

/// A small button at a row's end reading `label` and named `name`, with the arrow turning back;
/// it shows while its row is hovered or it holds focus.
pub(super) fn revealed(label: impl Into<String>, name: String) -> Button {
    let label = label.into();
    Button::new(name)
        .control_size(ControlSize::Small)
        .icon(&UNDO)
        .label_with(move |font, ink| text(label).font(font).color(ink))
}
