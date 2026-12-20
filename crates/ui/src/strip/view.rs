//! How the strip draws: the layer that blocks input, the wash of the page color over the whole
//! window, and the pill centered 10 points below its top edge, as variant D of
//! `docs/design/scoped-pages/prototypes/progress.html` draws them. The pill is an overlay surface,
//! fully rounded, and its progress line is Kit's progress with no track. The wash and the pill
//! enter and leave with Kit's overlay motion.

use super::flow::held;
use super::{Shown, Strip, close, done_label};
use crate::pages::import::review::place_name;
use crate::state::State;
use rune::{Color, El, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Loader, Progress};
use skillbinder_design::icons::ALERT_CIRCLE;
use skillbinder_design::progress::{LINE, PERCENT_MIN, PILL_HEIGHT, PILL_TOP, share};
use skillbinder_design::tokens::{icon as glyph, opacity, radius, space, text as style};

/// The percent a held strip shows.
const HELD_PERCENT: u8 = 50;

/// The strip over everything else in the window: a modal layer that takes every pointer event
/// and key and keeps Tab inside it, with the wash and the pill once revealed. Escape closes the
/// Done pill and does nothing else.
pub(crate) fn view(s: &State, strip: &Strip, k: &Kit) -> El {
    let shown = match (strip.shown(), held(s)) {
        (Shown::Working(_), true) => Shown::Working(HELD_PERCENT),
        (shown, _) => shown,
    };
    let layer = el()
        .key("activation-strip-layer")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .label(strip.activity.title())
        .modal_trap()
        .on_escape(|s: &mut State, _| close(s, false));
    let pill = match shown {
        Shown::Blocker => return layer,
        Shown::Working(percent) => {
            let snapshot = &s.snapshot;
            let tooltip = strip.tooltip(|directory| {
                place_name(
                    directory,
                    &snapshot.agents,
                    &snapshot.workspaces,
                    &snapshot.home,
                )
            });
            working_pill(strip.activity.label(), percent, tooltip, k)
        }
        Shown::Done(waiting) => done_pill(waiting, k),
    };
    let wash = el()
        .key("activation-strip-wash")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(k.alpha(k.c.page, opacity::WASH))
        .token_motion(k.motion.overlay)
        .a11y_hidden();
    let centered = row()
        .key("activation-strip-row")
        .pin(Some(0.0), Some(PILL_TOP), Some(0.0), None)
        .justify_center()
        .child(pill.token_motion(k.motion.overlay));
    layer.child(wash).child(centered)
}

/// The pill's surface: an overlay surface like a menu's, fully rounded.
fn pill(k: &Kit) -> El {
    let surface = row()
        .key("activation-strip")
        .h(PILL_HEIGHT)
        .items_center()
        .radius(radius::FULL)
        .clip_rounded(radius::FULL)
        .fill(k.c.surface_raised)
        .border(1.0, k.c.border_weak);
    k.elevate(surface, &k.elevation.md)
}

/// The running pill: Kit's loader, the label, the percent, and the progress line along its bottom
/// edge. Assistive technology reads the label and percent once, through the progress line: a
/// progress indicator named by the label, with the percent as its value.
fn working_pill(label: &'static str, percent: u8, tooltip: String, k: &Kit) -> El {
    // Kit's own label would draw above the line; the name goes on the indicator alone.
    let line = Progress::new(Some(share(percent)))
        .height(LINE)
        .color(k.c.bg_accent)
        .track_color(Color::TRANSPARENT)
        .build(k)
        .label(label)
        .key("activation-strip-progress")
        .pin(Some(0.0), None, Some(0.0), Some(0.0));
    pill(k)
        .px(space::LG)
        .gap(space::MD)
        .help(tooltip)
        .child(Loader::new().size(glyph::SM).build(k).a11y_hidden())
        .child(
            text(label)
                .key("activation-strip-label")
                .font(style::LABEL_MD)
                .color(k.c.text_base)
                .a11y_hidden(),
        )
        .child(
            text(format!("{percent}%"))
                .key("activation-strip-percent")
                .font(style::LABEL_MD.features("'tnum' 1"))
                .color(k.c.text_muted)
                .min_w(PERCENT_MIN)
                .a11y_hidden(),
        )
        .child(line)
}

/// The Done pill: the warning glyph, `Done · N need attention`, Review, and Close.
fn done_pill(waiting: usize, k: &Kit) -> El {
    let button = |label: &str, variant, review: bool| {
        Button::new(label)
            .variant(variant)
            .control_size(ControlSize::Small)
            .on_press(move |s: &mut State| close(s, review))
            .build(k)
    };
    pill(k)
        .pl(space::MD)
        .pr(space::XS)
        .gap(space::SM)
        .child(
            icon(&ALERT_CIRCLE, glyph::MD)
                .color(k.c.warning.fg)
                .a11y_hidden(),
        )
        .child(
            text(done_label(waiting))
                .key("activation-strip-label")
                .font(style::LABEL_MD)
                .color(k.c.text_base)
                .mr(space::XS),
        )
        .child(button("Review", ButtonVariant::Submit, true).key("activation-strip-review"))
        .child(button("Close", ButtonVariant::Neutral, false).key("activation-strip-close"))
}
