//! Explore's pieces: a skill's Trending card, a creator's chip and avatar, the installs this week
//! or on skills.sh, "N skills", and the skeletons that stand in while the catalog first loads.

use super::query::{Found, Ranked, Source, new_in_library};
use super::{install, pick};
use crate::dialogs::skill_detail;
use crate::skill_list::{item::title, new_chip};
use crate::state::State;
use rune::{Cursor, El, IntoPressHandler, Tx, col, el, icon, row, text};
use rune_kit::{FocusRingMetrics, Kit, Skeleton};
use skillbinder_design::avatar::avatar;
use skillbinder_design::explore::{
    CHIP_GAP, CHIP_PADDING, CREATOR_AVATAR, CREATOR_CHIP_WIDTH, SKELETON_LINE,
};
use skillbinder_design::icons::FIRE;
use skillbinder_design::library::TILE_GAP;
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{icon as glyph, radius, space, text as style};
use skillbinder_proto::{CatalogOrigin, CatalogSkill, Creator};

/// The skeleton lines' widths, as shares of what they stand in for.
const SKELETON_NAME: (i32, i32) = (1, 2);
const SKELETON_WIDE: (i32, i32) = (9, 10);
const SKELETON_NARROW: (i32, i32) = (7, 10);

/// `drawn` as a button keyed `key` and named `name`: a click, Enter, or Space on it runs `press`.
/// The controls inside it keep their own clicks and keys.
pub(super) fn pressable<M>(
    drawn: El,
    key: impl Into<String>,
    name: &str,
    press: impl IntoPressHandler<M>,
) -> El {
    drawn
        .key(key.into())
        .role("button")
        .label(name)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .on_press(press)
}

/// `drawn`, `found`'s card or row, keyed `key`: a button that opens its detail dialog, which
/// returns the focus to it, and which shows it selected behind it.
pub(super) fn opens(s: &State, drawn: El, key: String, found: Found, k: &Kit) -> El {
    let (offer, opener) = (found.offer(), key.clone());
    let open = move |s: &mut State, tx: &mut Tx| {
        skill_detail::open(s, offer.clone(), opener.clone(), tx);
    };
    let drawn = pressable(drawn, key, found.name(), open)
        .description(found.about().unwrap_or_default())
        .hover_fill(k.c.hover);
    match skill_detail::shows(s, found) {
        true => drawn.fill(k.c.hover),
        false => drawn,
    }
}

/// A creator's avatar `size` points across: the cached image, or their initials.
pub(crate) fn creator_avatar(s: &State, creator: &Creator, size: f32, k: &Kit) -> El {
    let image = creator.avatar.as_deref();
    let image = image.and_then(|path| s.images.ready(path));
    avatar(&creator.name, image, size, k)
}

/// `found`'s installs after the fire glyph, with the tooltip naming what they count.
pub(crate) fn installs(found: Found, k: &Kit) -> Option<El> {
    let label = found.installs()?;
    let this_week = matches!(
        found,
        Found::Skill(CatalogSkill {
            origin: CatalogOrigin::Curated { .. },
            ..
        })
    );
    let tip = match this_week {
        true => "Installs over the last 7 days",
        false => "All-time installs on skills.sh",
    };
    let shown = row()
        .key(format!("explore-installs-{}", found.key()))
        .gap(space::XS)
        .items_center()
        .child(icon(&FIRE, glyph::XS).color(k.c.warning.fg).a11y_hidden())
        .child(caption(label, k).truncate().shrink().min_w(0.0))
        .shrink()
        .min_w(0.0)
        .help(tip);
    Some(shown)
}

/// A muted `caption` line.
pub(crate) fn caption(line: impl Into<String>, k: &Kit) -> El {
    text(line.into()).font(style::CAPTION).color(k.c.text_muted)
}

/// "N skills".
pub(super) fn skill_count(skills: usize) -> String {
    match skills {
        1 => "1 skill".to_owned(),
        skills => format!("{skills} skills"),
    }
}

/// A Trending card: the name, with the New chip of a New library skill, two description lines,
/// installs this week and the Install action, then a failed install's error line.
pub(super) fn card(s: &State, skill: &CatalogSkill, k: &Kit) -> El {
    let found = Found::Skill(skill);
    let new = new_in_library(&s.snapshot, skill).map(|id| new_chip(id, k));
    let end = row()
        .w_full()
        .gap(space::SM)
        .items_center()
        // The narrowest tile cuts the installs short, never the action.
        .children(installs(found, k).map(|installs| installs.grow(1.0)))
        .child(install::action(s, found, k));
    let footer = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(TILE_GAP)
        .child(end)
        .children(install::error_line(s, found, k));
    let title = title(&skill.name, false, new, k);
    let drawn = skill_card(title, skill.description.as_str(), footer, false, k);
    opens(s, drawn, card_key(found), found, k)
}

pub(super) fn card_key(found: Found) -> String {
    format!("explore-card-{}", found.key())
}

/// A Popular creators chip: the avatar, the name, and how many skills; a press narrows Explore to
/// the creator.
pub(super) fn creator_chip(s: &State, ranked: &Ranked, k: &Kit) -> El {
    let creator = ranked.creator;
    let name = text(creator.name.as_str())
        .font(style::LABEL_SM)
        .color(k.c.text_base)
        .truncate()
        .min_w(0.0);
    let lines = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(name)
        .child(caption(skill_count(ranked.skills), k));
    let drawn = chip_frame(k)
        .child(creator_avatar(s, creator, CREATOR_AVATAR, k))
        .child(lines);
    let source = Source::Creator(creator.id.clone());
    let key = format!("explore-creator-{}", creator.id);
    let narrow = move |s: &mut State, tx: &mut Tx| pick(s, Some(source.clone()), tx);
    let chip = pressable(drawn, key, &creator.name, narrow).hover_fill(k.c.hover);
    // The row of chips scrolls and would cut a ring drawn outside them.
    let ring = FocusRingMetrics::inset(space::XXS);
    k.focus_ring(chip, ring.width, ring.offset)
}

fn chip_frame(k: &Kit) -> El {
    row()
        .w(CREATOR_CHIP_WIDTH)
        .gap(CHIP_GAP)
        .padding(CHIP_PADDING)
        .items_center()
        .radius(radius::LG)
        .fill(k.c.page)
        .border(1.0, k.c.border_base)
}

/// A skeleton line `share` of its parent wide, standing in for text while it loads.
pub(crate) fn skeleton_line((of, whole): (i32, i32), k: &Kit) -> El {
    let share = of as f32 / whole as f32;
    let line = Skeleton::new().height(SKELETON_LINE).color(k.c.hover);
    line.build(k).w_frac(share)
}

/// A card standing in for a Trending skill while the catalog first loads.
pub(super) fn skeleton_card(index: usize, k: &Kit) -> El {
    let lines = [SKELETON_NAME, SKELETON_WIDE, SKELETON_NARROW];
    let lines = lines.map(|share| skeleton_line(share, k));
    let lines = col().w_full().gap(space::SM).children(lines);
    skill_card(lines, "", el(), false, k)
        .key(format!("explore-skeleton-card-{index}"))
        .a11y_hidden()
}

/// A chip standing in for a creator while the catalog first loads.
pub(super) fn skeleton_chip(index: usize, k: &Kit) -> El {
    let avatar = Skeleton::new().circle(CREATOR_AVATAR).color(k.c.hover);
    let lines = [SKELETON_WIDE, SKELETON_NAME].map(|share| skeleton_line(share, k));
    let lines = col().grow(1.0).gap(space::XS).children(lines);
    chip_frame(k)
        .child(avatar.build(k))
        .child(lines)
        .key(format!("explore-skeleton-chip-{index}"))
        .a11y_hidden()
}
