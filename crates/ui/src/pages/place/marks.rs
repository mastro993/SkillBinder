//! What a place page marks a library skill with after the marks every page shows: how a
//! workspace's copy meets the one your agents read, and the folders of the place holding a copy
//! edited in place.

use super::Listing;
use crate::pages::library::copies::agent_rows;
use crate::pages::library::targets::{held, sharing};
use crate::pages::workspace::targets::NAME_SEPARATOR;
use crate::place::Resolved;
use crate::presets::active_preset;
use rune::{Color, El, Icon, icon, row};
use rune_kit::Kit;
use skillbinder_design::icons::{PENCIL_EDIT, ROBOT};
use skillbinder_design::tokens::{icon as glyph, radius};
use skillbinder_proto::{AppSnapshot, CopyState, Overlap, Skill, Targets};

pub(super) fn view(listing: &Listing, skill: &Skill, k: &Kit) -> Vec<El> {
    let id = &skill.id;
    let overlap = match listing.place {
        Resolved::Workspace(workspace) => workspace.overlaps.get(id),
        Resolved::Agents { .. } => None,
    };
    let overlap = overlap.map(|overlap| {
        let names = your_agents(&listing.s.snapshot, skill);
        let key = format!("overlap-{id}");
        let glyph = (&ROBOT, k.c.text_base);
        mark(key, glyph, overlap_label(*overlap), &names).fill(k.c.hover)
    });
    let edited = edited_in(listing, skill).map(|names| {
        let glyph = (&PENCIL_EDIT, k.c.text_muted);
        mark(format!("edited-{id}"), glyph, "Changed here", &names)
    });
    overlap.into_iter().chain(edited).collect()
}

/// `art` in a square, read as `label`, its tooltip adding `names`.
fn mark(key: String, (art, ink): (&'static Icon, Color), label: &str, names: &str) -> El {
    row()
        .size(glyph::LG, glyph::LG)
        .center()
        .radius(radius::XS)
        .child(icon(art, glyph::SM).color(ink))
        .role("image")
        .label(label)
        .help(format!("{label}\n{names}"))
        .key(key)
}

/// How an agent reading the skill here and in your agents treats the two copies.
fn overlap_label(overlap: Overlap) -> &'static str {
    match overlap {
        Overlap::Twice => "Also in your agents",
        Overlap::Hidden => "Hidden by your agents",
        Overlap::Overrides => "Overrides your agents",
        Overlap::OneCopy => "One copy is used",
    }
}

/// "All agents", or the names of your agents the active preset holds `skill` for.
fn your_agents(snapshot: &AppSnapshot, skill: &Skill) -> String {
    let targets = active_preset(snapshot).and_then(|preset| skill.presets.get(&preset.id));
    if targets == Some(&Targets::AllAgents) {
        return "All agents".to_owned();
    }
    let rows = agent_rows(&snapshot.agents, &snapshot.home);
    let names: Vec<&str> = rows
        .iter()
        .filter(|row| held(targets, &sharing(row, &rows)))
        .map(|row| row.name.as_str())
        .collect();
    names.join(NAME_SEPARATOR)
}

/// The names of the place's folders holding a copy of `skill` edited in place, if any.
fn edited_in(listing: &Listing, skill: &Skill) -> Option<String> {
    let copies = &listing.library.copies;
    let edited = |folder: &str| {
        copies.iter().any(|copy| {
            copy.skill == skill.id
                && copy.directory == folder
                && matches!(copy.state, CopyState::Edited { .. })
        })
    };
    let folders = listing.folders.iter().map(|folder| &folder.row);
    let names: Vec<&str> = folders
        .filter(|row| edited(&row.resolved))
        .map(|row| row.name.as_str())
        .collect();
    (!names.is_empty()).then(|| names.join(NAME_SEPARATOR))
}
