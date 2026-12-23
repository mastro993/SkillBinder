//! A plugin skill's row or grid tile (ADR 0041): its slug, a chip naming its plugin, its
//! description, and the logos of the agents that have the plugin. It is read-only, and opens
//! nothing until plugin pages are on this build (#338).

use super::item::{description, lines, slug};
use crate::logos::agent_logo;
use crate::snapshot_query::PluginEntry;
use rune::{El, icon, row};
use rune_kit::{Kit, ListRow};
use skillbinder_design::avatar_stack::avatar_stack;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::PUZZLE;
use skillbinder_design::library::AVATAR_LIMIT;
use skillbinder_design::logo::Logo;
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{icon as glyph, space};
use skillbinder_proto::{LibraryView, Plugin};

pub(crate) fn view(entry: &PluginEntry, layout: LibraryView, k: &Kit) -> El {
    let PluginEntry { plugin, skill } = entry;
    let name = format!("{}-{}", plugin.id, skill.slug);
    let managed = format!("Managed by plugin {}", plugin.name);
    let mark = [
        icon(&PUZZLE, glyph::XS).color(ChipTone::Neutral.ink(k)),
        ChipTone::Neutral
            .label(plugin.name.as_str(), k)
            .key("plugin-name"),
    ];
    let mark = chip(ChipTone::Neutral, mark, k)
        .key(format!("plugin-chip-{name}"))
        .help(managed.as_str());
    let title = row()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .child(slug(&skill.slug, false, k))
        .child(mark);
    match layout {
        LibraryView::List => {
            let lines = lines([title, description(&skill.description, false, k)]);
            // The row hides its text from assistive technology behind its label.
            ListRow::new(skill.slug.as_str())
                .key(format!("plugin-skill-row-{name}"))
                .title_with(move |_, _| lines)
                .trailing(agents(plugin, k))
                .build(k)
                .description(format!("{managed}\n{}", skill.description))
        }
        LibraryView::Grid => skill_card(
            title,
            skill.description.as_str(),
            agents(plugin, k),
            false,
            k,
        )
        .key(format!("plugin-skill-card-{name}")),
    }
}

/// The logos of the agents that have `plugin`.
fn agents(plugin: &Plugin, k: &Kit) -> El {
    let installs = plugin.installs.iter();
    let logos: Vec<Logo> = installs
        .map(|install| agent_logo(install.agent.id()))
        .collect();
    avatar_stack(&logos, AVATAR_LIMIT, k.c.page, k.c.page, k)
        .help(format!("Installed by plugin {}", plugin.name))
}
