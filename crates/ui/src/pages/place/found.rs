//! A found skill's row or grid tile, which opens nothing, since a found skill has no page: its
//! slug with its validation glyph and a Not in library chip, or for an ignored skill an Ignored
//! chip with the slug and description dimmed; its description; and where it was found. It ends
//! with Ignore and Import…, or Stop ignoring, shown while it is hovered or holds the focus.

use super::{Listing, ignoring};
use crate::dialogs::import_skills;
use crate::pages::workspace::targets::NAME_SEPARATOR;
use crate::place::Resolved;
use crate::skill_list::item::{description, lines, slug};
use crate::skill_list::validation;
use crate::snapshot_query::FoundRow;
use crate::state::State;
use rune::{El, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, ListRow};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::LibraryView;
use std::collections::BTreeSet;

pub(super) fn view(listing: &Listing, found: &FoundRow, k: &Kit) -> El {
    let shown = found.shown;
    let (label, tone) = match found.ignored {
        true => ("Ignored", ChipTone::Neutral),
        false => ("Not in library", ChipTone::Outline),
    };
    let glyph = validation(
        format!("found-validation-{}", found.key),
        shown.validation,
        &shown.messages,
        k,
    );
    let title = row()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(slug(&shown.slug, found.ignored, k))
        .children(glyph)
        .child(chip(tone, [tone.label(label, k).key("tag")], k));
    let about = match shown.description.as_str() {
        "" => "No description",
        about => about,
    };
    let found_in = found_in(listing, found);
    let line = found_in.as_ref().map(|line| {
        text(line.as_str())
            .key("where")
            .font(style::MONO_SM)
            .color(k.c.text_muted)
            .truncate()
            .min_w(0.0)
    });
    let buttons = buttons(listing, found, k);
    let drawn = match listing.fit.layout {
        LibraryView::List => {
            let about_line = description(about, found.ignored, k);
            let lines = lines([title, about_line].into_iter().chain(line));
            // The row hides its text from assistive technology behind its label.
            let read = [label, about].into_iter().chain(found_in.as_deref());
            ListRow::new(shown.slug.as_str())
                .key(format!("found-row-{}", found.key))
                .title_with(move |_, _| lines)
                .trailing(buttons)
                .build(k)
                .description(read.collect::<Vec<_>>().join("\n"))
        }
        LibraryView::Grid => {
            let line = el().grow(1.0).min_w(0.0).children(line);
            let footer = row()
                .grow(1.0)
                .min_w(0.0)
                .gap(space::SM)
                .items_center()
                .child(line)
                .child(buttons);
            skill_card(title, about, footer, found.ignored, k)
                .key(format!("found-tile-{}", found.key))
        }
    };
    drawn
        .hover_group()
        .children(ignoring::flashing(listing.s, found.key, k))
}

/// Ignore and Import…, which opens the Import skills dialog with only this skill; or Stop ignoring
/// for an ignored skill.
fn buttons(listing: &Listing, found: &FoundRow, k: &Kit) -> El {
    let s = listing.s;
    let (slug, key) = (found.shown.slug.clone(), found.key.to_owned());
    let blocked = s.gate.blocked(&s.snapshot);
    let refused = s.gate.blocked_or_syncing(&s.snapshot);
    let button = |label: &'static str, name: String, inert: bool| {
        Button::new(name)
            .variant(ButtonVariant::Outline)
            .control_size(ControlSize::Small)
            .label_with(move |font, ink| text(label).font(font).color(ink))
            .aria_disabled(inert)
    };
    let shown = if found.ignored {
        let stop = button("Stop ignoring", format!("Stop ignoring {slug}"), refused)
            .on_press(move |s: &mut State| ignoring::stop(s, slug.clone(), key.clone()))
            .build(k)
            .key(format!("found-stop-ignoring-{}", found.key));
        vec![stop]
    } else {
        let opener = format!("found-import-{key}");
        let import = button("Import…", format!("Import {slug}"), blocked)
            .on_press({
                let (opener, only) = (opener.clone(), BTreeSet::from([key.clone()]));
                move |s: &mut State| import_skills::open(s, &opener, Some(only.clone()))
            })
            .build(k)
            .key(opener);
        let ignore = button("Ignore", format!("Ignore {slug}"), refused)
            .variant(ButtonVariant::Ghost)
            .help("Ignore everywhere: never offered for import")
            .on_press(move |s: &mut State| ignoring::ignore(s, vec![slug.clone()]))
            .build(k)
            .key(format!("found-ignore-{key}"));
        vec![ignore, import]
    };
    row().gap(space::XS).children(shown).group_opacity(0.0, 1.0)
}

/// Where the skill was found: on a workspace's page the directories holding it there, then on
/// every page the other places it was found in.
fn found_in(listing: &Listing, found: &FoundRow) -> Option<String> {
    let here = match listing.place {
        Resolved::Workspace(workspace) => found.dirs_in(workspace),
        Resolved::Agents { .. } => Vec::new(),
    };
    let also = found.also_in(&listing.s.snapshot);
    let here = (!here.is_empty()).then(|| here.join(NAME_SEPARATOR));
    let also = (!also.is_empty()).then(|| {
        let places = also.join(NAME_SEPARATOR);
        format!("Also found in {places}")
    });
    let line: Vec<String> = here.into_iter().chain(also).collect();
    (!line.is_empty()).then(|| line.join(" · "))
}
