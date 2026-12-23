//! What a library skill's row or tile on a place's page ends in: the warning glyph while a copy
//! needs review, a workspace row's agents button, and Delete, which removes the skill from this
//! place only, at once. While anything blocks, or the workspace's folder is missing, both are
//! inert.

use super::{Listing, agents_menu};
use crate::place::Resolved;
use crate::removal;
use crate::skill_list::unsettled;
use crate::state::State;
use rune::{El, row};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit};
use skillbinder_design::icons::DELETE;
use skillbinder_design::tokens::space;
use skillbinder_proto::Skill;

pub(super) fn view(listing: &Listing, skill: &Skill, k: &Kit, layer: &mut Vec<El>) -> El {
    let agents = match listing.place {
        Resolved::Workspace(workspace) => {
            Some(agents_menu::view(listing, workspace, &skill.id, k, layer))
        }
        Resolved::Agents { .. } => None,
    };
    row()
        .gap(space::SM)
        .items_center()
        .shrink()
        .min_w(0.0)
        .children(unsettled(listing.s, &skill.id, k))
        .children(agents)
        .child(delete(listing, skill, k))
}

/// The small ghost Delete button.
fn delete(listing: &Listing, skill: &Skill, k: &Kit) -> El {
    let label = format!("Remove from {}", listing.place.name());
    let (at, id) = (listing.at.clone(), skill.id.clone());
    IconButton::new(&DELETE)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(label.as_str())
        .label(label)
        .aria_disabled(listing.inert())
        .on_press(move |s: &mut State| removal::remove(s, &at, &id))
        .build(k)
        .key(format!("place-remove-{}", skill.id))
}
