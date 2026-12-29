//! The Presets section: Default first, then the presets in their order, each with its glyph in its
//! color and the number of skills it holds. A click activates a preset through the progress strip
//! (ADR 0007), and its row shows active at once: a faint fill in its color and a check. "+" names
//! a new preset after the rows, which shows faded until the library holds it; a refused create
//! removes it and the error notice says why. Rename in a preset's menu names it in place, and a
//! drag moves it; Default keeps its name and place.

use super::menu;
use super::rows::{self, Edit, Rows};
use super::{Edits, preset_menu, unfold};
use crate::activity::Activity;
use crate::name_field::NameField;
use crate::presets::{active_fill, glyph, preset_ink, resolved_active};
use crate::short_work;
use crate::state::{Change, State};
use crate::tray::activate_preset;
use rune::{Cx, Drag, El, Tx, icon, row, text};
use rune_kit::{Hsv, IconButton, IconButtonVariant, Kit, SidebarRow, SidebarSection};
use skillbinder_design::icons::{CHECK_BOLD, PLUS};
use skillbinder_design::sidebar::{DETAIL_SIZE, FIELD_INSET};
use skillbinder_design::tokens::{opacity, space};
use skillbinder_proto::{
    LibrarySnapshot, OrganizationChange, Preset, PresetColor, PresetIcon, PresetId,
    SidebarSection as Section,
};

pub(super) const FIELD: &str = "preset-name-field";
const ADD: &str = "preset-create";

pub(super) fn key(id: &PresetId) -> String {
    format!("preset-{id}")
}

pub(super) fn rows(s: &mut State) -> Option<&mut Rows<PresetId>> {
    s.window.as_mut().map(|window| &mut window.sidebar.presets)
}

/// The presets in their order: Default, which stays first, then those a drag moves.
pub(super) fn ordered(library: &LibrarySnapshot) -> (Option<&Preset>, Vec<&Preset>) {
    let mut stored: Vec<&Preset> = library.library.presets.iter().collect();
    stored.sort_by_key(|preset| preset.position);
    let default = stored.iter().position(|preset| preset.is_default());
    let default = default.map(|at| stored.remove(at));
    (default, stored)
}

pub(super) fn section(
    s: &State,
    library: &LibrarySnapshot,
    edits: &Edits,
    k: &Kit,
    cx: &Cx<State>,
    layer: &mut Vec<El>,
) -> SidebarSection {
    let shown = &edits.presets;
    let (default, movable) = ordered(library);
    let ids: Vec<PresetId> = movable.iter().map(|preset| preset.id.clone()).collect();
    let spans = rows::spans(&ids, key, cx);
    let stored = resolved_active(&library.library.presets, &library.library.active_preset);
    let active = switching(s, edits, library).or(stored.map(|preset| preset.id.clone()));
    let count = |id: &PresetId| {
        let skills = library.library.skills.iter();
        skills
            .filter(|skill| skill.presets.contains_key(id))
            .count()
    };
    let field_width = s.sidebar.pane.width() - FIELD_INSET;
    let mut row_of = |preset: &Preset, index: Option<usize>| {
        let renaming = Edit::Rename(preset.id.clone());
        if shown.edit.as_ref() == Some(&renaming) {
            let look = (preset.icon, preset.color);
            return field(shown, &renaming, look, field_width, k);
        }
        let slot = cx.layout(&key(&preset.id)).map_or(0.0, |rect| rect[1]);
        let drag = index.and(spans.clone());
        let name = shown.name(&preset.id, &preset.name);
        let row = preset_row(preset, name, active.as_ref(), count(&preset.id), drag, k)
            .offset(0.0, shown.order.offset(&preset.id, slot));
        let row = shown.order.grabbed(&preset.id, row);
        preset_menu::wrap(s, preset, index, movable.len(), row, k, layer)
    };
    let stored = |name: &str| movable.iter().any(|preset| preset.name == name.trim());
    let creating = shown.creating.as_ref().filter(|(name, _)| !stored(name));
    let follows = |id: Option<&PresetId>| {
        let follows = creating.filter(|(_, after)| after.as_ref() == id);
        follows.map(|(name, _)| pending_row(name, k))
    };
    let mut drawn: Vec<El> = Vec::new();
    if let Some(preset) = default {
        drawn.push(row_of(preset, None));
        drawn.extend(follows(Some(&preset.id)));
    }
    for (at, id) in shown.order.order(&ids).iter().enumerate() {
        if let Some(preset) = movable.iter().find(|preset| &preset.id == id) {
            drawn.push(row_of(preset, Some(at)));
            drawn.extend(follows(Some(id)));
        }
    }
    drawn.extend(follows(None));
    if shown.edit == Some(Edit::Create) {
        let look = (PresetIcon::default(), None);
        drawn.push(field(shown, &Edit::Create, look, field_width, k));
    }
    let add = IconButton::new(&PLUS)
        .variant(IconButtonVariant::GhostMuted)
        .label("Add preset")
        .help("Add preset")
        .aria_disabled(s.gate.blocked(&s.snapshot))
        .on_press(start_create)
        .build(k)
        .key(ADD);
    super::section(s, "Presets", Section::Presets, false)
        .action(add)
        .rows(drawn)
}

/// A new preset's row, faded until the library holds it.
fn pending_row(name: &str, k: &Kit) -> El {
    let glyph_of = rows::row_glyph(glyph(PresetIcon::default()), k.c.icon_muted);
    SidebarRow::new(name)
        .avatar(glyph_of)
        .build(k)
        .key("preset-creating")
        .opacity(opacity::DISABLED)
}

/// A preset's row: its glyph in its color, `name`, the check while it is active, and its count. A click activates it, and a drag among `spans` moves it, unless it is Default.
fn preset_row(
    preset: &Preset,
    name: &str,
    active: Option<&PresetId>,
    count: usize,
    spans: Option<Vec<(PresetId, crate::reorder::Span)>>,
    k: &Kit,
) -> El {
    let is_active = active == Some(&preset.id);
    let tint = preset.color.map(|color| preset_ink(Some(color), k));
    let ink = tint.unwrap_or(match is_active {
        true => k.c.icon_base,
        false => k.c.icon_muted,
    });
    let check = is_active.then(|| {
        icon(&CHECK_BOLD, DETAIL_SIZE)
            .color(tint.unwrap_or(k.c.text_base))
            .key(format!("preset-active-{}", preset.id))
            .label("Active preset")
    });
    let trailing = row().gap(space::XS).items_center().children(check).child(
        text(rows::count(count))
            .font(k.ty.small)
            .color(k.c.text_faint)
            .a11y_hidden(),
    );
    let id = preset.id.clone();
    let built = SidebarRow::new(name)
        .avatar(rows::row_glyph(glyph(preset.icon), ink))
        .trailing(trailing)
        .on_select(move |s: &mut State, _: &mut Tx| activate(s, id.clone()))
        .build(k)
        .key(key(&preset.id))
        .description(rows::count(count))
        // Arrowing through the list moves focus without switching presets.
        .no_focus_follows();
    let built = match is_active {
        true => built.fill(active_fill(preset.color, k)),
        false => built,
    };
    if preset.is_default() {
        return built;
    }
    let id = preset.id.clone();
    built.on_drag(move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
        if let Some(order) = rows::drag(s, rows, &id, drag, spans.as_deref()) {
            save_order(s, order);
        }
    })
}

/// Switches to preset `id` through the progress strip; its row shows active at once.
fn activate(s: &mut State, id: PresetId) {
    let before = s.gate.change.clone();
    activate_preset(s, id.clone());
    if s.gate.change != before
        && let Some(window) = &mut s.window
    {
        window.sidebar.switching = Some(id);
    }
}

/// The preset a click switches to, while that switch runs.
fn switching(s: &State, edits: &Edits, library: &LibrarySnapshot) -> Option<PresetId> {
    let Some(Change::Running(Activity::Switching { preset: name })) = &s.gate.change else {
        return None;
    };
    let id = edits.switching.as_ref()?;
    let presets = &library.library.presets;
    let preset = presets.iter().find(|preset| &preset.id == id)?;
    (&preset.name == name).then(|| id.clone())
}

/// Saves the order of the presets after Default, Default first.
pub(super) fn save_order(s: &mut State, order: Vec<PresetId>) {
    let Some(library) = &s.snapshot.library else {
        return;
    };
    let default = ordered(library).0.map(|preset| preset.id.clone());
    let order = default.into_iter().chain(order).collect();
    let client = s.svc.client.clone();
    let change = OrganizationChange::ReorderPresets { order };
    let saving = async move { client.change_organization(change).await };
    if !short_work::run(s, saving, |s, _| rows::settle(s, rows)) {
        rows::settle(s, rows);
    }
}

/// The name field in a preset's place, or after the rows for a new one.
fn field(
    shown: &Rows<PresetId>,
    edit: &Edit<PresetId>,
    (glyph_of, color): (PresetIcon, Option<PresetColor>),
    width: f32,
    k: &Kit,
) -> El {
    let returns_to = match edit {
        Edit::Create => ADD.to_owned(),
        Edit::Rename(id) => key(id),
    };
    let ink = color.map_or(k.c.icon_muted, |color| preset_ink(Some(color), k));
    let field = NameField {
        key: FIELD.to_owned(),
        label: "Preset name",
        width,
        edit: |s: &mut State| rows(s).map(|rows| &mut rows.name),
        save,
        cancel: |s: &mut State| {
            if let Some(rows) = rows(s) {
                rows.edit = None;
            }
        },
        returns_to,
    };
    rows::field_row(
        FIELD,
        rows::row_glyph(glyph(glyph_of), ink),
        field.build(&shown.name, k),
    )
}

fn start_create(s: &mut State, tx: &mut Tx) {
    unfold(s, Section::Presets, tx);
    rows::open(s, rows, FIELD, Edit::Create, String::new(), tx);
}

pub(super) fn start_rename(s: &mut State, id: &PresetId, name: &str, tx: &mut Tx) {
    unfold(s, Section::Presets, tx);
    rows::open(
        s,
        rows,
        FIELD,
        Edit::Rename(id.clone()),
        name.to_owned(),
        tx,
    );
}

/// Enter in the name field: a new preset shows by its name until the library holds it, and a
/// renamed one shows its new name while it saves; a refused rename shows the stored name again. A blank name cancels; while anything blocks, Enter saves nothing and
/// leaves the field open.
fn save(s: &mut State, tx: &mut Tx) {
    let Some(rows_now) = rows(s) else {
        return;
    };
    let Some(edit) = rows_now.edit.clone() else {
        return;
    };
    let returns_to = match &edit {
        Edit::Create => ADD.to_owned(),
        Edit::Rename(id) => key(id),
    };
    let name = rows_now.name.text.trim().to_owned();
    let unchanged = match &edit {
        Edit::Rename(id) => stored_name(s, id) == Some(name.as_str()),
        Edit::Create => false,
    };
    if name.is_empty() || unchanged {
        if let Some(rows) = rows(s) {
            rows.edit = None;
        }
        tx.focus(&returns_to, true);
        return;
    }
    let change = match &edit {
        Edit::Create => OrganizationChange::CreatePreset { name: name.clone() },
        Edit::Rename(id) => OrganizationChange::RenamePreset {
            id: id.clone(),
            name: name.clone(),
        },
    };
    let client = s.svc.client.clone();
    let saving = async move { client.change_organization(change).await };
    let landed = |s: &mut State, _: &_| {
        if let Some(rows) = rows(s) {
            (rows.creating, rows.renamed) = (None, None);
        }
    };
    if short_work::run(s, saving, landed)
        && let Some(rows) = rows(s)
    {
        rows.edit = None;
        match edit {
            Edit::Create => rows.creating = Some((name, None)),
            Edit::Rename(id) => rows.renamed = Some((id, name)),
        }
        tx.focus(&returns_to, true);
    }
}

fn stored_name<'a>(s: &'a State, id: &PresetId) -> Option<&'a str> {
    let library = s.snapshot.library.as_ref()?;
    let preset = library.library.presets.iter().find(|p| &p.id == id)?;
    Some(preset.name.as_str())
}

/// Clones preset `id`: the copy shows faded after it, by the name the engine gives it, until the
/// library holds it.
pub(super) fn clone(s: &mut State, id: PresetId, name: String) {
    menu::close(s);
    let client = s.svc.client.clone();
    let change = OrganizationChange::ClonePreset { id: id.clone() };
    let saving = async move { client.change_organization(change).await };
    let landed = |s: &mut State, _: &_| {
        if let Some(rows) = rows(s) {
            rows.creating = None;
        }
    };
    if short_work::run(s, saving, landed)
        && let Some(rows) = rows(s)
    {
        rows.creating = Some((name, Some(id)));
    }
}

/// The color the Custom picker starts at for `preset`.
pub(super) fn start_color(preset: &Preset, k: &Kit) -> Hsv {
    Hsv::from_color(preset_ink(preset.color, k))
}
