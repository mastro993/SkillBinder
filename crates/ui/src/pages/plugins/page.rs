//! A plugin's page, one scroll (variant C), crumbed Library › Plugins › name: its header, the
//! Agents card with each of your plugin agents' status and Install, Update, or Uninstall, its
//! Skills, then its README rendered like a skill's SKILL.md.

use super::{agents, crumbs, file, open, plugin, plugin_tile};
use crate::shell::Page;
use crate::state::{Route, State};
use rune::{El, Icon, Tx, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, ListRow};
use skillbinder_design::breadcrumb::breadcrumb;
use skillbinder_design::card_list::card_list;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{FOLDER, GITHUB, PACKAGE};
use skillbinder_design::markdown::untrusted_markdown;
use skillbinder_design::section_header::section_header;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{Plugin, PluginFile, PluginId, PluginSource, repository_url};

/// Plugin `id`'s page, blank once no read lists it and the page keeps none.
pub(crate) fn view(s: &State, id: &PluginId, k: &Kit) -> Page {
    let Some(plugin) = plugin(s, id) else {
        return Page::plain(el());
    };
    let body = col()
        .key("plugin-page")
        .w_full()
        .gap(space::XXL)
        .child(header(plugin, k))
        .child(agents::card(s, plugin, k))
        .child(skills(plugin, k))
        .children(readme(s, id, k));
    Page {
        title: Some(breadcrumb(crumbs(k), plugin.name.as_str(), k)),
        actions: Vec::new(),
        toolbar: None,
        body,
    }
}

/// `header` over `body`.
pub(super) fn section(header: El, body: El) -> El {
    col().w_full().gap(space::MD).child(header).child(body)
}

/// The plugin's mark, name, description, source, repository link, and highest version.
fn header(plugin: &Plugin, k: &Kit) -> El {
    let source = match &plugin.source {
        PluginSource::Marketplace { name, .. } => Some(fact(&PACKAGE, name, k)),
        PluginSource::Npm(package) => Some(fact(&PACKAGE, package, k)),
        PluginSource::Local => Some(fact(&FOLDER, "Local", k)),
        PluginSource::Git(_) => None,
    };
    let repository = plugin.source.repository().map(|repository| {
        let url = repository_url(repository);
        Button::new(repository)
            .variant(ButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .icon(&GITHUB)
            .help("Open in browser")
            .on_press(move |_: &mut State, tx: &mut Tx| {
                let _ = tx.open_url(&url);
            })
            .build(k)
            .key("plugin-repository")
    });
    let version = plugin.version().map(|version| {
        let label = ChipTone::Neutral.label(version, k).key("plugin-version");
        chip(ChipTone::Neutral, [label], k)
    });
    let facts = row()
        .gap(space::LG)
        .items_center()
        .children(source)
        .children(repository)
        .children(version);
    let name = text(plugin.name.as_str())
        .key("plugin-name")
        .font(style::TITLE_MD)
        .color(k.c.text_base)
        .wrap();
    let description = text(plugin.description.as_str())
        .key("plugin-description")
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .wrap();
    let lines = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(space::XS)
        .child(name)
        .child(description)
        .child(facts);
    row()
        .w_full()
        .gap(space::LG)
        .child(plugin_tile(glyph::LG, space::XXXL + space::MD, k))
        .child(lines)
}

/// A glyph and a label on one muted caption line, as the header names the plugin's source.
fn fact(art: &'static Icon, label: &str, k: &Kit) -> El {
    let mark = icon(art, glyph::SM).color(k.c.text_muted).a11y_hidden();
    let label = text(label.to_owned())
        .font(style::CAPTION)
        .color(k.c.text_muted);
    row()
        .key("plugin-source")
        .gap(space::XS)
        .items_center()
        .child(mark)
        .child(label)
}

/// The plugin's skills, each opening its page; "No skills" without one.
fn skills(plugin: &Plugin, k: &Kit) -> El {
    let count = text(plugin.skills.len().to_string())
        .key("plugin-skills-count")
        .font(style::CAPTION_SM)
        .color(k.c.text_muted);
    let header = section_header("plugin-skills-header", "Skills", Some(count), k);
    if plugin.skills.is_empty() {
        let none = text("No skills")
            .key("plugin-no-skills")
            .font(style::BODY_SM);
        return section(header, none.color(k.c.text_muted));
    }
    let rows = plugin.skills.iter().map(|skill| {
        let route = Route::PluginSkill(plugin.id.clone(), skill.slug.clone());
        ListRow::new(skill.slug.as_str())
            .key(format!("plugin-skill-{}", skill.slug))
            .description(skill.description.as_str())
            .chevron()
            .on_press(open(route))
            .build(k)
    });
    section(header, card_list(rows, k).key("plugin-skills"))
}

/// The README, once read; a plugin without one has no section.
fn readme(s: &State, id: &PluginId, k: &Kit) -> Option<El> {
    let body = match file(s, &Route::Plugin(id.clone()))? {
        PluginFile::Missing => return None,
        PluginFile::TooLarge => text("This README is larger than the 128 KiB preview limit.")
            .key("plugin-readme-too-large")
            .font(style::BODY_MD)
            .color(k.c.text_muted),
        PluginFile::Text(readme) => {
            untrusted_markdown::<State>(format!("plugin-readme-{id}"), readme, k)
        }
    };
    let header = section_header("plugin-readme-header", "README", None, k);
    Some(section(header, body))
}
