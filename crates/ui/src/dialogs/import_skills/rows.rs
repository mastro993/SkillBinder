//! The dialog's list (D3 to D7, I10): Select all, or "No new skills found." when every found
//! skill is ignored, then each place's header with its tri-state checkbox, glyph, name, count,
//! and Ignore all, then its rows, then the Ignored group. A row is ticked with its checkbox or a
//! press anywhere on it outside its controls.

use super::ignored::{flashing, group as ignored_group, ignore_all_button, ignore_button};
use super::{ImportSkills, tick_every, toggle, versions};
use crate::pages::import::list::{Count, Group, Place, Row, groups, ignored_rows, rows, tickable};
use crate::state::State;
use rune::{Cursor, El, col, icon, row, text};
use rune_kit::{Badge, BadgeVariant, Checkbox, Kit, Spinner};
use skillbinder_design::card_list::card_list;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::icons::{CODE_FOLDER, ROBOT, SEARCH};
use skillbinder_design::library::{ROW_GAP, ROW_PADDING_X, ROW_PADDING_Y};
use skillbinder_design::tokens::{icon as glyph, opacity, space, text as style};
use skillbinder_proto::{FoundImport, ValidationStatus};
use std::collections::BTreeSet;

/// The bordered list of the rows the search matches, dimmed while it is prepared again.
pub(super) fn view(s: &State, dialog: &ImportSkills, found: &FoundImport, k: &Kit) -> El {
    let search = dialog.search.text.trim().to_lowercase();
    let snapshot = &s.snapshot;
    let groups = groups(found, &snapshot.workspaces, &snapshot.ignored);
    let ignored = ignored_rows(found, &snapshot.ignored);
    let empty = BTreeSet::new();
    let ticked = dialog.ticked.as_ref().unwrap_or(&empty);
    let head = if groups.is_empty() {
        row().px(ROW_PADDING_X).py(ROW_PADDING_Y).child(muted(
            "No new skills found.",
            "import-nothing",
            k,
        ))
    } else {
        select_all(&groups, ticked, &search, k)
    };
    let mut items = vec![head];
    let mut matched = false;
    for (index, group) in groups.iter().enumerate() {
        let shown: Vec<&Row<'_>> = group
            .rows
            .iter()
            .filter(|row| row.matches(&search))
            .collect();
        if shown.is_empty() {
            continue;
        }
        matched = true;
        items.push(group_head(s, index, group, ticked, k));
        items.extend(
            shown
                .into_iter()
                .map(|found| offered(s, dialog, found, ticked, k)),
        );
    }
    let ignored_matched = ignored.iter().any(|row| row.matches(&search));
    items.extend(ignored_group(s, dialog, &ignored, &search, k));
    if !search.is_empty() && !matched && !ignored_matched {
        let title = format!("No skills match '{search}'");
        items.push(EmptyState::icon("import-no-match", &SEARCH, title).build(k));
    }
    let fade = if dialog.refreshing() {
        opacity::INACTIVE
    } else {
        1.0
    };
    card_list(items, k).key("import-list").opacity(fade)
}

/// A `caption` line in the muted tone, keyed `key`.
fn muted(line: impl Into<String>, key: &str, k: &Kit) -> El {
    text(line.into())
        .key(key)
        .font(style::CAPTION)
        .color(k.c.text_muted)
}

/// Select all, with how many ticked skills the search hides.
fn select_all(groups: &[Group<'_>], ticked: &BTreeSet<String>, search: &str, k: &Kit) -> El {
    let count = Count::of(ticked, rows(groups));
    let hidden = rows(groups)
        .filter(|row| row.tickable() && ticked.contains(row.key()) && !row.matches(search))
        .count();
    let all = ticking(count, tickable(rows(groups)), "Select all", None, k).key("import-check-all");
    row()
        .key("import-select-all")
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_center()
        .child(all)
        .children(
            (hidden > 0).then(|| muted(format!("{hidden} selected not shown"), "import-hidden", k)),
        )
}

/// A place's header: its checkbox with the place's glyph, name, and count of skills, then
/// Ignore all.
fn group_head(
    s: &State,
    index: usize,
    group: &Group<'_>,
    ticked: &BTreeSet<String>,
    k: &Kit,
) -> El {
    let glyph_of = match &group.place {
        Place::Agents => &ROBOT,
        Place::Workspace(_) => &CODE_FOLDER,
    };
    let name = group.place.name(&s.snapshot.workspaces);
    let label = row()
        .gap(space::SM)
        .items_center()
        .child(icon(glyph_of, glyph::SM).color(k.c.text_muted))
        .child(
            text(name.clone())
                .font(style::LABEL_MD)
                .color(k.c.text_base),
        )
        .child(muted(
            group.rows.len().to_string(),
            &format!("import-group-count-{index}"),
            k,
        ));
    let count = Count::of(ticked, &group.rows);
    let check = ticking(count, tickable(&group.rows), &name, Some(label), k)
        .key(format!("import-check-group-{index}"));
    row()
        .key(format!("import-group-{index}"))
        .w_full()
        .px(ROW_PADDING_X)
        .py(space::XS)
        .gap(ROW_GAP)
        .items_center()
        .justify_between()
        .fill(k.c.hover)
        .child(check)
        .child(ignore_all_button(index, group, k))
}

/// A checkbox labelled `label` ticking or unticking the skills `keys`: ticked once one import's
/// worth of them are, partly ticked while only some are, when a press ticks them all.
fn ticking(count: Count, keys: Vec<String>, label: &str, content: Option<El>, k: &Kit) -> El {
    let on = !count.full();
    let check = Checkbox::new(count.full())
        .indeterminate(count.partial())
        .label(label)
        .disabled(count.able == 0)
        .on_toggle(move |s: &mut State| tick_every(s, &keys, on));
    match content {
        Some(content) => check.content(content),
        None => check,
    }
    .build(k)
}

/// One found skill: its checkbox, slug, tags, description, and versions, with Ignore at its end.
fn offered(
    s: &State,
    dialog: &ImportSkills,
    found: &Row<'_>,
    ticked: &BTreeSet<String>,
    k: &Kit,
) -> El {
    let key = found.key();
    let able = found.tickable();
    let shown = found.shown();
    let slug = shown.map_or(key, |version| version.slug.as_str());
    let toggled = key.to_owned();
    let check = Checkbox::new(ticked.contains(key))
        .label(slug)
        .hide_label()
        .disabled(!able)
        .on_toggle(move |s: &mut State| toggle(s, &toggled))
        .build(k)
        .key(format!("import-check-{key}"));
    let blocked = shown.is_some_and(|v| v.validation == ValidationStatus::Blocked);
    let tag = |label: &str, variant| Badge::new(label).variant(variant).build(k);
    let choosing = dialog.choosing.as_ref().is_some_and(|(at, _)| at == key);
    let title = row()
        .gap(space::SM)
        .items_center()
        .min_w(0.0)
        .child(
            text(slug.to_owned())
                .key(format!("import-slug-{key}"))
                .font(style::LABEL_MD)
                .color(k.c.text_base)
                .truncate()
                .min_w(0.0),
        )
        .children(
            found
                .invalid()
                .then(|| tag("Invalid", BadgeVariant::Warning)),
        )
        .children(blocked.then(|| tag("Blocked", BadgeVariant::Neutral)))
        .children(choosing.then(|| {
            Spinner::new()
                .build(k)
                .key(format!("import-choosing-{key}"))
        }));
    let description = shown
        .map(|version| version.description.clone())
        .filter(|description| !description.is_empty())
        .map(|description| {
            text(description)
                .font(style::CAPTION)
                .color(k.c.text_muted)
                .truncate()
                .min_w(0.0)
        });
    let lines = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(space::XXS)
        .child(title)
        .children(description)
        .child(versions::view(s, dialog, found, k));
    let drawn = row()
        .key(format!("import-row-{key}"))
        .w_full()
        .px(ROW_PADDING_X)
        .py(ROW_PADDING_Y)
        .gap(ROW_GAP)
        .items_start()
        .hover_group()
        .child(check)
        .child(lines)
        .child(ignore_button(found, k).group_opacity(0.0, 1.0))
        .children(flashing(dialog, Some(key), k));
    if !able {
        return drawn.opacity(opacity::INACTIVE);
    }
    let pressed = key.to_owned();
    drawn
        .cursor(Cursor::Pointer)
        .hover_fill(k.c.hover)
        .on_press(move |s: &mut State| toggle(s, &pressed))
}
