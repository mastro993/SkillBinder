//! A library skill's row or grid tile, which opens the skill's page: its slug and marks, its
//! folder, its description, and what the page ends it in.

use super::{Fit, marks::marks};
use crate::place_popover::tile_group;
use crate::state::{Route, State};
use rune::{Cursor, El, col, row, text};
use rune_kit::{Kit, ListRow};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::library::NAME_CHIP_SHARE;
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{opacity, space, text as style};
use skillbinder_proto::{FolderId, LibrarySnapshot, LibraryView, Skill, SkillId};

/// A library skill as one page lists it.
pub(crate) struct Item<'a> {
    pub skill: &'a Skill,
    /// Its slug, folder, and description fade: it is on nowhere.
    pub faded: bool,
    /// The page's own marks, after the ones every page shows.
    pub marks: Vec<El>,
    /// What assistive technology reads of those marks, which a row hides with its title.
    pub described: Option<String>,
    /// Its folder's name, where the page shows it.
    pub folder: Option<&'a str>,
    /// What it ends in.
    pub end: El,
}

/// The key of `skill`'s row or tile.
pub(crate) fn key(layout: LibraryView, skill: &SkillId) -> String {
    match layout {
        LibraryView::List => format!("skill-row-{skill}"),
        LibraryView::Grid => format!("skill-card-{skill}"),
    }
}

/// The name of folder `id`, while the library has it.
pub(crate) fn folder_name<'a>(
    library: &'a LibrarySnapshot,
    id: Option<&FolderId>,
) -> Option<&'a str> {
    let mut folders = library.library.folders.iter();
    let folder = folders.find(|folder| Some(&folder.id) == id)?;
    Some(&folder.name)
}

/// `item`'s row or tile.
pub(crate) fn view(s: &State, item: Item, fit: Fit, k: &Kit) -> El {
    let Item {
        skill,
        faded,
        marks,
        described,
        folder,
        end,
    } = item;
    let marks = all_marks(s, skill, faded, marks, folder, k);
    let title = title(skill.id.as_str(), faded, marks, k);
    let details = s
        .snapshot
        .library
        .as_ref()
        .and_then(|l| l.details.get(&skill.id));
    let description = details.map_or("", |details| details.description.as_str());
    let key = key(fit.layout, &skill.id);
    let id = skill.id.clone();
    let open = move |s: &mut State| s.navigate(|nav| nav.go(Route::Skill(id.clone())));
    let drawn = match fit.layout {
        LibraryView::List => {
            let description = self::description(description, faded, k);
            let lines = lines([title, description.key(format!("desc-{}", skill.id))]);
            ListRow::new(skill.id.as_str())
                .key(key)
                .title_with(move |_, _| lines)
                .trailing(end)
                .on_press(open)
                .build(k)
        }
        LibraryView::Grid => skill_card(title, description, end, faded, k)
            .key(key)
            .role("button")
            .label(skill.id.as_str())
            .focusable(true)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .hover_fill(k.c.hover)
            .hover_group_shared(tile_group(&skill.id))
            .on_press(open),
    };
    match described {
        Some(line) => drawn.description(line),
        None => drawn,
    }
}

/// A row's lines, one under the other.
pub(crate) fn lines(lines: impl IntoIterator<Item = El>) -> El {
    col().min_w(0.0).gap(space::XXS).children(lines)
}

/// A row's or tile's title line: the slug, dimmed while `faded` and cut short where the line is
/// too narrow, then its `marks`.
pub(crate) fn title(slug: &str, faded: bool, marks: impl IntoIterator<Item = El>, k: &Kit) -> El {
    let slug = text(slug.to_owned())
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .truncate()
        .shrink()
        .min_w(0.0)
        .opacity(fade(faded));
    row()
        .w_full()
        .shrink()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(slug)
        .children(marks)
}

/// A title line's chip for a `name` someone chose, after its `glyph`, cut short where it would
/// crowd out the slug.
pub(super) fn name_chip(glyph: Option<El>, name: El, k: &Kit) -> El {
    let name = name.truncate().shrink().min_w(0.0);
    chip(ChipTone::Neutral, glyph.into_iter().chain([name]), k).max_w_frac(NAME_CHIP_SHARE)
}

/// A row's one-line description, dimmed while `faded`.
pub(crate) fn description(line: &str, faded: bool, k: &Kit) -> El {
    text(line.to_owned())
        .font(style::CAPTION)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0)
        .opacity(fade(faded))
}

fn fade(faded: bool) -> f32 {
    match faded {
        true => opacity::INACTIVE,
        false => 1.0,
    }
}

/// The skill's marks, then the page's `own`, and its folder, which fades with the slug.
fn all_marks(
    s: &State,
    skill: &Skill,
    faded: bool,
    own: Vec<El>,
    folder: Option<&str>,
    k: &Kit,
) -> impl Iterator<Item = El> {
    let tag = folder.map(|folder| {
        let name = ChipTone::Neutral.label(folder, k).key("tag");
        name_chip(None, name, k).opacity(fade(faded))
    });
    marks(s, skill, k).into_iter().chain(own).chain(tag)
}
