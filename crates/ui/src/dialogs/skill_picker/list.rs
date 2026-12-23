//! The picker's library pane: the search, the library's folders, and a card of the skills both
//! keep, which scrolls on its own. A press on a skill's checkbox or anywhere on its row picks or
//! drops it. A skill the place holds already is ticked, inactive, and dimmed.

use super::{SkillPicker, edit, open_in};
use crate::dialogs::tick_row::tick_row;
use crate::place::Resolved;
use crate::presets::active_preset;
use crate::skill_list::item::{description, lines, slug};
use crate::skill_list::update_mark;
use crate::snapshot_query::{library_folders, searched};
use crate::state::State;
use rune::{El, ScrollSpec, TextEdit, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Checkbox, ControlSize, Kit, SegmentedControl, TextInput};
use skillbinder_design::card_list::card_list;
use skillbinder_design::dialog::SEARCH_WIDTH;
use skillbinder_design::empty_state::EmptyState;
use skillbinder_design::icons::{LIBRARIES, SEARCH};
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{Folder, FolderId, LibrarySnapshot, Skill, SkillId};

pub(super) fn view(s: &State, picker: &SkillPicker, place: &Resolved, k: &Kit) -> El {
    let Some(library) = &s.snapshot.library else {
        return col().grow(1.0);
    };
    let search = picker.search.text.trim().to_lowercase();
    let folders = library_folders(library);
    // A folder deleted meanwhile leaves All chosen.
    let folder = folders
        .iter()
        .find(|f| Some(&f.id) == picker.folder.as_ref());
    let folder = folder.map(|folder| &folder.id);
    let segments = (!folders.is_empty()).then(|| segments(s, &folders, folder, &search, k));
    let field = TextInput::new(&picker.search)
        .placeholder("Search library")
        .label("Search library")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(Some(SEARCH_WIDTH))
        .on_edit_opt(|s: &mut State| open_in(s.window.as_mut()).map(|picker| &mut picker.search))
        .build(k)
        .key("picker-search");
    let active = active_preset(&s.snapshot).map(|preset| &preset.id);
    let held = place.skills(&s.snapshot, active);
    let here = |id: &SkillId| held.iter().any(|skill| &skill.id == id);
    let shown = searched(&s.snapshot, folder, &search);
    let rows: Vec<El> = shown
        .into_iter()
        .map(|skill| listed(s, picker, library, skill, here(&skill.id), k))
        .collect();
    let list = match rows.is_empty() {
        true => empty(library.library.skills.is_empty(), k),
        false => card_list(rows, k),
    };
    let head = row()
        .w_full()
        .flex_wrap()
        .gap(space::MD)
        .items_center()
        .child(field)
        .children(segments);
    let scrolling = col()
        .key("picker-list")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(list);
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .min_h(0.0)
        .gap(space::LG)
        .child(head)
        .child(scrolling)
}

/// All, then each folder, each with how many skills it holds that the search matches.
fn segments(
    s: &State,
    folders: &[&Folder],
    chosen: Option<&FolderId>,
    search: &str,
    k: &Kit,
) -> El {
    let ids: Vec<Option<FolderId>> = std::iter::once(None)
        .chain(folders.iter().map(|folder| Some(folder.id.clone())))
        .collect();
    let names = folders.iter().map(|folder| folder.name.as_str());
    let labels: Vec<&str> = std::iter::once("All").chain(names).collect();
    let picked = ids.iter().position(|id| id.as_ref() == chosen);
    let mut control = SegmentedControl::new(&labels, picked)
        .fit()
        .key("picker-folders")
        .label("Library folder");
    for (index, id) in ids.iter().enumerate() {
        let count = searched(&s.snapshot, id.as_ref(), search).len();
        let counted = text(count.to_string())
            .key(format!("picker-folders-count-{index}"))
            .font(style::CAPTION)
            .color(k.c.text_muted);
        control = control
            .segment_key(index, format!("picker-folders-{index}"))
            .trailing(index, counted);
    }
    control
        .on_pick(move |s: &mut State, index: usize, _: &mut Tx| {
            if let Some(picker) = open_in(s.window.as_mut()) {
                picker.folder = ids[index].clone();
            }
        })
        .build(k)
}

/// One library skill, already `here` or not.
fn listed(
    s: &State,
    picker: &SkillPicker,
    library: &LibrarySnapshot,
    skill: &Skill,
    here: bool,
    k: &Kit,
) -> El {
    let id = &skill.id;
    let picked = picker.selection.contains(id);
    let pick = |id: SkillId| {
        move |s: &mut State| edit(s, |selection, uses| selection.pick(id.clone(), uses))
    };
    let check = Checkbox::new(here || picked)
        .label(id.as_str())
        .hide_label()
        .disabled(here)
        .on_toggle(pick(id.clone()))
        .build(k)
        .key(format!("picker-check-{id}"));
    let title = row()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(slug(id.as_str(), false, k))
        .children(update_mark(s, id, format!("picker-update-{id}"), k));
    let about = library.details.get(id);
    let about = about.map_or("", |details| details.description.as_str());
    let words = lines([title, description(about, false, k)]).grow(1.0);
    let row = tick_row([check, words], (!here).then(|| pick(id.clone())), k)
        .key(format!("picker-skill-{id}"));
    match (here, picked) {
        (true, _) => row.help("Already here"),
        (false, true) => row.fill(k.c.hover),
        (false, false) => row,
    }
}

/// Why nothing is listed: the library is empty, or nothing matches, with Clear search.
fn empty(library_empty: bool, k: &Kit) -> El {
    if library_empty {
        return EmptyState::icon("picker-empty", &LIBRARIES, "No skills in your library").build(k);
    }
    let clear = Button::new("Clear search")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Small)
        .on_press(|s: &mut State| {
            if let Some(picker) = open_in(s.window.as_mut()) {
                picker.folder = None;
                picker.search = TextEdit::default();
            }
        })
        .build(k)
        .key("picker-clear-search");
    EmptyState::icon("picker-empty", &SEARCH, "No skills match")
        .action(clear)
        .build(k)
}
