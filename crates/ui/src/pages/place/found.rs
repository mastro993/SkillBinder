//! A found skill's row or grid tile, which opens nothing, since a found skill has no page: its
//! slug with its validation glyph and a Not in library chip, or for an ignored skill an Ignored
//! chip with the slug and description dimmed; its description; and where it was found.

use super::Listing;
use crate::pages::workspace::targets::NAME_SEPARATOR;
use crate::place::Resolved;
use crate::skill_list::item::{description, lines, slug};
use crate::skill_list::validation;
use crate::snapshot_query::FoundRow;
use rune::{El, el, row, text};
use rune_kit::{Kit, ListRow};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::LibraryView;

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
    match listing.fit.layout {
        LibraryView::List => {
            let about_line = description(about, found.ignored, k);
            let lines = lines([title, about_line].into_iter().chain(line));
            // The row hides its text from assistive technology behind its label.
            let read = [label, about].into_iter().chain(found_in.as_deref());
            ListRow::new(shown.slug.as_str())
                .key(format!("found-row-{}", found.key))
                .title_with(move |_, _| lines)
                .build(k)
                .description(read.collect::<Vec<_>>().join("\n"))
        }
        LibraryView::Grid => {
            let footer = el().children(line);
            skill_card(title, about, footer, found.ignored, k)
                .key(format!("found-tile-{}", found.key))
        }
    }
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
