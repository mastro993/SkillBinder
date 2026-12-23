//! A place page's head in the header's title slot: the place's icon, its name, for a directory
//! more of your agents read a stack of their logos, and the directory in the muted mono style;
//! and the header's actions.

use crate::logos::{agent_logo, reader_logo};
use crate::pages::agents::skills::{agent_name, your_agents};
use crate::pages::library::copies::{AgentRow, Reader};
use crate::pages::workspace::targets::NAME_SEPARATOR;
use crate::place::Resolved;
use crate::presets::preset_chip;
use crate::state::State;
use crate::workspace_icon::workspace_icon;
use rune::{El, row, text};
use rune_kit::Kit;
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::logo::Logo;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{AgentOption, AppSnapshot, Preset};

/// Agents the stack shows before the rest collapse into `+N`.
const MEMBERS: usize = 3;

pub(super) fn title(s: &State, place: &Resolved, k: &Kit) -> El {
    let members = match place {
        Resolved::Workspace(_) => None,
        Resolved::Agents { row, ids } => members(&s.snapshot, row, ids, k),
    };
    let line = |key: &'static str, line: String| text(line).key(key);
    let name = line("page-name", place.name().to_owned())
        .font(style::TITLE_MD)
        .color(k.c.text_base);
    let dot = text("·").font(style::TITLE_MD).color(k.c.text_muted);
    let path = line("page-path", place.path(&s.snapshot.home))
        .font(style::MONO_SM)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0);
    row()
        .key("page-head")
        .min_w(0.0)
        .gap(space::MD)
        .items_center()
        .child(
            row()
                .size(glyph::LG, glyph::LG)
                .center()
                .child(icon(s, place, glyph::MD, k)),
        )
        .child(name)
        .children(members)
        .child(dot.a11y_hidden())
        .child(path)
}

/// The place's icon, `size` points square: the workspace's image or glyph, an agent's logo, or
/// Universal's glyph.
pub(super) fn icon(s: &State, place: &Resolved, size: f32, k: &Kit) -> El {
    match place {
        Resolved::Workspace(workspace) => workspace_icon(s, workspace, k.c.icon_muted, size, k),
        Resolved::Agents { row, .. } => reader_logo(&row.reader).el(size, k.c.text_base, false),
    }
}

/// The logos of your agents reading the directory, by id in `ids`: every one of Universal's, and
/// the others an agent shares it with, if any.
fn members(snapshot: &AppSnapshot, row: &AgentRow, ids: &[String], k: &Kit) -> Option<El> {
    let (label, own) = match &row.reader {
        Reader::Universal(_) => ("Used by", None),
        Reader::Agent(id) => ("Shared with", Some(id)),
    };
    let listed = |agent: &&AgentOption| ids.contains(&agent.id) && own != Some(&agent.id);
    let members = your_agents(&snapshot.agents).into_iter().filter(listed);
    let (logos, names): (Vec<Logo>, Vec<String>) = members
        .map(|agent| (agent_logo(&agent.id), agent_name(agent, &snapshot.home)))
        .unzip();
    (!logos.is_empty()).then(|| {
        avatar_stack(&logos, MEMBERS, k.c.page, k.c.page, k)
            .key("agent-members")
            .help(format!("{label} {}", names.join(NAME_SEPARATOR)))
    })
}

/// The header's actions: for your agents, the `active` preset's chip, since every change on the
/// page is saved to it.
pub(super) fn actions(place: &Resolved, active: Option<&Preset>, k: &Kit) -> Vec<El> {
    let preset = match place {
        Resolved::Workspace(_) => None,
        Resolved::Agents { .. } => active,
    };
    let chip = preset.map(|preset| preset_chip("agent-preset-chip", preset, k));
    chip.into_iter().collect()
}
