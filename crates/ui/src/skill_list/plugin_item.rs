//! A plugin skill's row or grid tile (ADR 0041, L1): its slug, a chip naming its plugin, its
//! description, and the logos of the agents that have the plugin, read-only. The chip and the
//! agents open the plugin's page, the rest of the row the plugin skill's page. A plugin Off
//! everywhere draws its skills dimmed. A library skill whose slug a listed plugin skill shares
//! is marked "Also in <plugin>" (L2).

use super::item::{description, lines, name_chip, title};
use crate::pages::plugins::install_logos;
use crate::snapshot_query::PluginEntry;
use crate::state::{Route, State};
use rune::{Cursor, El, icon, row};
use rune_kit::{Kit, ListRow};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{ARROW_RIGHT, PUZZLE};
use skillbinder_design::library::NAME_CHIP_SHARE;
use skillbinder_design::skill_card::skill_card;
use skillbinder_design::tokens::{icon as glyph, opacity, space};
use skillbinder_proto::{LibraryView, Plugin, SkillId};

pub(crate) fn view(entry: &PluginEntry, layout: LibraryView, k: &Kit) -> El {
    let PluginEntry { plugin, skill } = entry;
    let name = format!("{}-{}", plugin.id, skill.slug);
    let faded = !entry.active();
    let managed = format!("Managed by plugin {}", plugin.name);
    let puzzle = icon(&PUZZLE, glyph::XS).color(ChipTone::Neutral.ink(k));
    let label = ChipTone::Neutral.label(plugin.name.as_str(), k);
    let mark = name_chip(Some(puzzle), label.key("plugin-name"), k)
        .key(format!("plugin-chip-{name}"))
        .help(managed.as_str())
        .opacity(fade(faded));
    let mark = opens_plugin(mark, plugin);
    let title = title(&skill.slug, faded, [mark], k);
    let route = Route::PluginSkill(plugin.id.clone(), skill.slug.clone());
    let open = move |s: &mut State| s.navigate(|nav| nav.go(route.clone()));
    match layout {
        LibraryView::List => {
            let lines = lines([title, description(&skill.description, faded, k)]);
            // The row hides its text from assistive technology behind its label.
            ListRow::new(skill.slug.as_str())
                .key(format!("plugin-skill-row-{name}"))
                .title_with(move |_, _| lines)
                .trailing(agents(entry, k))
                .on_press(open)
                .build(k)
                .description(format!("{managed}\n{}", skill.description))
        }
        LibraryView::Grid => {
            let card = skill_card(
                title,
                skill.description.as_str(),
                agents(entry, k),
                faded,
                k,
            );
            card.key(format!("plugin-skill-card-{name}"))
                .role("button")
                .label(skill.slug.as_str())
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .hover_fill(k.c.hover)
                .on_press(open)
        }
    }
}

fn fade(faded: bool) -> f32 {
    match faded {
        true => opacity::INACTIVE,
        false => 1.0,
    }
}

/// `element`, which a press turns into opening `plugin`'s page rather than what holds it. A
/// row hides its title from assistive technology, so the marks in it take no keyboard focus; the
/// agents beside the row are the keyboard's way to the plugin.
fn opens_plugin(element: El, plugin: &Plugin) -> El {
    let route = Route::Plugin(plugin.id.clone());
    element
        .role("button")
        .label(format!("Open plugin {}", plugin.name))
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut State| s.navigate(|nav| nav.go(route.clone())))
}

/// The logos of the agents that have the plugin and a chevron, which open the plugin.
fn agents(entry: &PluginEntry, k: &Kit) -> El {
    let plugin = entry.plugin;
    let line = format!("Installed by plugin {}", plugin.name);
    let help = match plugin.on_anywhere() {
        true => line,
        false => format!("{line} · Off"),
    };
    let agents = row()
        .key(format!("plugin-agents-{}-{}", plugin.id, entry.skill.slug))
        .gap(space::XS)
        .items_center()
        .help(help)
        .child(install_logos(plugin, k.c.page, k))
        .child(icon(&ARROW_RIGHT, glyph::SM).color(k.c.text_muted));
    opens_plugin(agents, plugin)
        .focusable(true)
        .press_on_return()
}

/// The outline mark "Also in caveman" of library skill `id`, whose slug `plugins`' skills share
/// (L2): it names the first plugin, its tooltip every one, and it opens the first plugin's page
/// rather than the skill's. It fades with a `faded` skill's folder tag.
pub(crate) fn also_in(id: &SkillId, plugins: &[&Plugin], faded: bool, k: &Kit) -> Option<El> {
    let first = plugins.first()?;
    let label = ChipTone::Outline.label(format!("Also in {}", first.name), k);
    let label = label.truncate().shrink().min_w(0.0);
    let mark = chip(ChipTone::Outline, [label], k)
        .max_w_frac(NAME_CHIP_SHARE)
        .key(format!("also-in-{id}"))
        .help(also_in_line(plugins)?)
        .opacity(fade(faded));
    Some(opens_plugin(mark, first))
}

/// The "Also in" mark's tooltip, which its row's description repeats for assistive technology;
/// none without `plugins`. The keyboard reaches those plugins from their skills' rows under All
/// skills, or from the Plugins tab.
pub(crate) fn also_in_line(plugins: &[&Plugin]) -> Option<String> {
    let names: Vec<&str> = plugins.iter().map(|plugin| plugin.name.as_str()).collect();
    (!names.is_empty()).then(|| also_in_plugins(&names))
}

/// "Also in plugin caveman", naming every plugin: "Also in plugin a and b", "a, b, and c".
fn also_in_plugins(names: &[&str]) -> String {
    let listed = match names {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    };
    format!("Also in plugin {listed}")
}

#[cfg(test)]
mod tests {
    use super::also_in_plugins;

    #[test]
    fn the_also_in_tooltip_names_every_plugin() {
        assert_eq!(also_in_plugins(&["caveman"]), "Also in plugin caveman");
        assert_eq!(
            also_in_plugins(&["caveman", "zz-tools"]),
            "Also in plugin caveman and zz-tools"
        );
        assert_eq!(
            also_in_plugins(&["a", "b", "c"]),
            "Also in plugin a, b, and c"
        );
    }
}
