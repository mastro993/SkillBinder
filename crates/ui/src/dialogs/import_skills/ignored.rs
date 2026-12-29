//! Ignoring found skills in the list (ADR 0033, design I2 to I11): Ignore on a row while it is
//! hovered or holds the focus, Ignore all on a place's header, and the Ignored group closing the
//! list, collapsed, whose rows have Stop ignoring. Each is saved at once through [`super::ignore`],
//! and Cancel keeps it.

use super::ignore::{ignore_found, stop_ignoring};
use super::{ImportSkills, edit};
use crate::pages::import::found::skill_directory;
use crate::pages::import::list::{Group, Row};
use crate::pages::import::review::place_name;
use crate::state::State;
use rune::{El, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};
use skillbinder_design::flash::flash;
use skillbinder_design::icons::{ARROW_DOWN, ARROW_RIGHT};
use skillbinder_design::library::{ROW_GAP, ROW_PADDING_X, ROW_PADDING_Y};
use skillbinder_design::tokens::{icon as glyph, space, text as style};

/// A slug the engine knows a row by: its shown version's spelling, else its key.
fn slug(row: &Row<'_>) -> String {
    row.shown()
        .map_or_else(|| row.key().to_owned(), |version| version.slug.clone())
}

/// A row's Ignore; the row reveals it while hovered or while the focus is inside it (I2).
pub(super) fn ignore_button(found: &Row<'_>, k: &Kit) -> El {
    let (slug, key) = (slug(found), found.key().to_owned());
    let ignored = [(slug.clone(), key.clone())];
    Button::new(format!("Ignore {slug}"))
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .label_with(|font, ink| text("Ignore").font(font).color(ink))
        .help("Don't offer this skill again")
        .on_press(move |s: &mut State| ignore_found(s, &ignored))
        .build(k)
        .key(format!("import-ignore-{key}"))
}

/// A place's Ignore all, which ignores every skill the group lists, those the search hides and
/// those that cannot be ticked included (I3).
pub(super) fn ignore_all_button(index: usize, group: &Group<'_>, k: &Kit) -> El {
    let rows: Vec<(String, String)> = group
        .rows
        .iter()
        .map(|row| (slug(row), row.key().to_owned()))
        .collect();
    let tooltip = match rows.len() {
        1 => "Don't offer this skill again".to_owned(),
        count => format!("Don't offer these {count} skills again"),
    };
    Button::new("Ignore all")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(tooltip)
        .on_press(move |s: &mut State| ignore_found(s, &rows))
        .build(k)
        .key(format!("import-ignore-group-{index}"))
}

/// The Ignored group, when any found skill is ignored: its header, then while it is open, or the
/// search matches some, those of `rows` the search matches (I5, I9).
pub(super) fn group(
    s: &State,
    dialog: &ImportSkills,
    rows: &[Row<'_>],
    search: &str,
    k: &Kit,
) -> Vec<El> {
    if rows.is_empty() {
        return Vec::new();
    }
    let matched: Vec<&Row<'_>> = rows.iter().filter(|row| row.matches(search)).collect();
    let open = dialog.ignored_open || (!search.is_empty() && !matched.is_empty());
    let toggle = Button::new("Ignored")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .leading(icon(
            if open { &ARROW_DOWN } else { &ARROW_RIGHT },
            glyph::SM,
        ))
        .expanded(open)
        .on_press(|s: &mut State| edit(s, |dialog| dialog.ignored_open = !dialog.ignored_open))
        .build(k)
        .key("import-ignored-toggle");
    let muted = |line: String, key: &str| {
        text(line)
            .key(key)
            .font(style::CAPTION)
            .color(k.c.text_muted)
    };
    let head = row()
        .key("import-ignored")
        .w_full()
        .px(ROW_PADDING_X)
        .py(space::XS)
        .gap(space::MD)
        .items_center()
        .fill(k.c.hover)
        .child(toggle)
        .child(muted(rows.len().to_string(), "import-ignored-count"))
        .child(muted(
            "Not offered or counted".to_owned(),
            "import-ignored-hint",
        ))
        .children(flashing(dialog, None, k));
    let shown = matched.into_iter().filter(|_| open);
    std::iter::once(head)
        .chain(shown.map(|found| ignored_row(s, found, k)))
        .collect()
}

/// The flash over the Ignored header for `None`, or the row `key`, while it is the one that
/// flashes.
pub(super) fn flashing(dialog: &ImportSkills, key: Option<&str>, k: &Kit) -> Option<El> {
    let on = dialog.flash.as_ref()?.on(key)?;
    Some(flash(on, k))
}

/// An ignored row: no checkbox but its space, the slug and description dimmed, where it was
/// found, and Stop ignoring (I6).
fn ignored_row(s: &State, found: &Row<'_>, k: &Kit) -> El {
    let (slug, key) = (slug(found), found.key().to_owned());
    let tick = found.tickable() && !found.invalid();
    let description = found
        .shown()
        .map(|version| version.description.clone())
        .unwrap_or_default();
    let stop = {
        let (slug, key) = (slug.clone(), key.clone());
        Button::new(format!("Stop ignoring {slug}"))
            .variant(ButtonVariant::Outline)
            .control_size(ControlSize::Small)
            .label_with(|font, ink| text("Stop ignoring").font(font).color(ink))
            .on_press(move |s: &mut State| stop_ignoring(s, &slug, &key, tick))
            .build(k)
            .key(format!("import-stop-ignoring-{}", found.key()))
    };
    let muted = k.c.text_muted;
    let lines = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(space::XXS)
        .child(
            text(slug)
                .key(format!("import-ignored-slug-{key}"))
                .font(style::LABEL_MD)
                .color(muted)
                .truncate()
                .min_w(0.0),
        )
        .children((!description.is_empty()).then(|| {
            text(description)
                .font(style::CAPTION)
                .color(muted)
                .truncate()
                .min_w(0.0)
        }))
        .child(
            text(found_in(s, found))
                .key(format!("import-found-in-{key}"))
                .font(style::CAPTION)
                .color(muted)
                .truncate()
                .min_w(0.0),
        );
    row()
        .key(format!("import-ignored-row-{key}"))
        .w_full()
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_start()
        .child(el().w(space::XL).a11y_hidden())
        .child(lines)
        .child(stop)
}

/// "Found in <places>", from every location of every version, each place once.
fn found_in(s: &State, found: &Row<'_>) -> String {
    let snapshot = &s.snapshot;
    let mut places: Vec<String> = Vec::new();
    let locations = found
        .skill
        .versions
        .iter()
        .flat_map(|version| &version.locations);
    for location in locations {
        let place = place_name(
            &skill_directory(location),
            &snapshot.agents,
            &snapshot.workspaces,
            &snapshot.home,
        );
        if !places.contains(&place) {
            places.push(place);
        }
    }
    format!("Found in {}", places.join(", "))
}
