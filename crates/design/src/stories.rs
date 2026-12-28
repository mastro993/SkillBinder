//! The playground's stories (ADR 0045), in `native-test` builds only: the token scales today, and
//! a story for each component in the README's catalog as components are rebuilt on Rune. A
//! `native-test` app mounts them; `--playground "<story>" --snap <path>` captures one with no
//! window.

mod components;
#[cfg(test)]
mod tests;

use crate::card_list::card_list;
use crate::flash::flash;
use crate::icons::CLOUD;
use crate::kit::kit;
use crate::notice::{
    danger_notice, glyph_notice, page_notice, quiet_notice, warning_notice, working_notice,
};
use crate::status_glyph::Status;
use crate::tokens::{radius, space, text as style};
use rune::{El, Playground, Story, col, el, text};
use rune_kit::{Kit, ListRow};

/// A story drawn from the kit alone, by its playground path.
type Stateless = (&'static str, fn(&Kit) -> El);

const STORIES: [Stateless; 22] = [
    ("Tokens/Type", type_levels),
    ("Tokens/Spacing", spacing),
    ("Tokens/Radius", radii),
    ("Atoms/Logo", components::logos),
    ("Atoms/Avatar", components::people),
    ("Molecules/AvatarStack", components::avatars),
    ("Atoms/Chip", components::chips),
    ("Atoms/ToggleChip", components::toggle_chips),
    ("Atoms/StatusGlyph", components::status_glyphs),
    ("Molecules/EmptyState", components::empty_states),
    ("Atoms/SectionHeader", components::section_headers),
    ("Atoms/HeaderTab", components::header_tabs),
    ("Molecules/SkillCard", components::skill_cards),
    ("Molecules/CardList", cards),
    ("Molecules/ListRow", components::list_rows),
    ("Molecules/SplitButton", components::split_buttons),
    ("Molecules/SelectTile", components::select_tiles),
    ("Molecules/CodeBlock", components::code_blocks),
    ("Atoms/Notice", notices),
    ("Atoms/Flash", flashes),
    ("Molecules/Breadcrumb", components::breadcrumbs),
    ("Organisms/Markdown", components::markdown),
];
/// The one story that keeps a state, which its folds change.
const DIFF: &str = "Organisms/DiffView";

/// Every story, for a playground on any app state `S`.
pub fn stories<S: 'static>() -> Playground<S> {
    let diff = Story::new(DIFF, components::sample_diff, |state, cx| {
        components::diff(state, &kit(cx.system_dark()))
    });
    STORIES
        .into_iter()
        .fold(Playground::new(), |playground, (name, view)| {
            let story = Story::new(name, || (), move |_: &(), cx| view(&kit(cx.system_dark())));
            playground.story(story)
        })
        .story(diff)
}

/// Each type level, named, in its own style.
fn type_levels(k: &Kit) -> El {
    sheet(k, style::ALL, |level| {
        text("Skills bind your agents")
            .font(*level)
            .color(k.c.text_base)
    })
}

/// Each spacing value as a bar that long.
fn spacing(k: &Kit) -> El {
    sheet(k, space::ALL, |value| {
        el().w(*value).h(space::MD).fill(k.c.bg_accent)
    })
}

/// Each corner radius on a square control.
fn radii(k: &Kit) -> El {
    sheet(k, radius::ALL, |value| {
        let side = space::CONTROL_MD;
        el().w(side).h(side).radius(*value).fill(k.c.bg_accent)
    })
}

/// A card of three list rows.
fn cards(k: &Kit) -> El {
    let rows =
        ["sql-review", "pdf-tools", "tailwind-helper"].map(|slug| ListRow::new(slug).build(k));
    story(k, card_list(rows, k))
}

/// The warning and the danger notice a row shows, then a page's in each tone and its muted forms.
fn notices(k: &Kit) -> El {
    let notices = col()
        .gap(space::XS)
        .child(warning_notice("notice", "Different copy there", k))
        .child(danger_notice("blocked", "Its name has a path separator", k))
        .child(page_notice("moved", Status::Info, "Its source changed", k))
        .child(page_notice("drift", Status::Warning, "Changed here", k))
        .child(page_notice(
            "failed",
            Status::Danger,
            "Couldn't fetch it",
            k,
        ))
        .child(page_notice("ready", Status::Success, "Git is ready", k))
        .child(quiet_notice("old", "Git 2.30.1 is too old", k))
        .child(working_notice("working", "Checking for Git…", k))
        .child(glyph_notice(
            "offline",
            &CLOUD,
            style::CAPTION,
            "Offline · showing the last catalog",
            k,
        ));
    story(k, notices)
}

/// A list row as its flash starts.
fn flashes(k: &Kit) -> El {
    let row = ListRow::new("sql-review").build(k).child(flash("flash", k));
    story(k, card_list([row], k))
}

/// A story's sample on the page.
fn story(k: &Kit, sample: El) -> El {
    col().padding(space::XL).fill(k.c.page).child(sample)
}

/// One entry per token, its `DESIGN.md` name over its sample.
fn sheet<T>(k: &Kit, tokens: &[(&str, T)], sample: impl Fn(&T) -> El) -> El {
    let entries = tokens.iter().map(|(name, token)| {
        let name = text(*name).font(style::MONO_SM).color(k.c.text_muted);
        col().gap(space::XXS).child(name).child(sample(token))
    });
    col()
        .gap(space::LG)
        .padding(space::XL)
        .fill(k.c.page)
        .children(entries)
}
