//! A plugin skill's own page (variant A), crumbed Library › Plugins › plugin › slug: its slug, its
//! description, a "From plugin" chip that opens the plugin, and "Also in Library" when the library
//! holds its slug (A15), then its front matter and SKILL.md as a library skill's page shows them.
//! A plugin skill is never a library skill, so the page has no activation, preset, or workspace
//! controls (A4).

use super::{crumbs, file, open, plugin};
use crate::pages::library::reveal;
use crate::shell::Page;
use crate::snapshot_query::library_twin;
use crate::state::{Route, State};
use rune::{Cursor, El, Icon, Tx, col, el, icon, row, text};
use rune_kit::Kit;
use skillbinder_design::breadcrumb::{breadcrumb, crumb};
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::icons::{LIBRARIES, PUZZLE};
use skillbinder_design::markdown::skill_file;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{PluginFile, PluginId, SkillId};

/// The page of plugin `id`'s skill `slug`, blank once no read lists the plugin.
pub(crate) fn view(s: &State, id: &PluginId, slug: &str, k: &Kit) -> Page {
    let Some(plugin) = plugin(s, id) else {
        return Page::plain(el());
    };
    let skill = plugin.skills.iter().find(|skill| skill.slug == slug);
    let description = skill.map_or("", |skill| skill.description.as_str());
    let twin = skill
        .and_then(|skill| library_twin(&s.snapshot, skill))
        .cloned();
    let from = outline(
        "plugin-skill-from",
        &PUZZLE,
        format!("From plugin {}", plugin.name),
        k,
    )
    .on_press(open(Route::Plugin(id.clone())));
    let also = twin.map(|twin| also_in_library(twin, k));
    let name = text(slug.to_owned())
        .key("plugin-skill-name")
        .font(style::TITLE_MD)
        .color(k.c.text_base)
        .wrap();
    let description = text(description.to_owned())
        .key("plugin-skill-description")
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .wrap();
    let chips = row()
        .gap(space::SM)
        .items_center()
        .child(from)
        .children(also);
    let head = col()
        .w_full()
        .gap(space::SM)
        .child(name)
        .child(description)
        .child(chips);
    let body = col()
        .key("plugin-skill-page")
        .w_full()
        .gap(space::XL)
        .child(head)
        .children(contents(s, id, slug, k));
    let [library, plugins] = crumbs(k);
    let to_plugin = crumb(
        "crumb-plugin",
        plugin.name.as_str(),
        open(Route::Plugin(id.clone())),
        k,
    );
    Page {
        title: Some(breadcrumb([library, plugins, to_plugin], slug, k)),
        actions: Vec::new(),
        toolbar: None,
        body,
    }
}

/// An outline chip keyed `key` reading `label` after the glyph `art`, which a press acts on.
fn outline(key: &str, art: &'static Icon, label: String, k: &Kit) -> El {
    let ink = ChipTone::Outline.ink(k);
    let mark = icon(art, glyph::XS).color(ink).a11y_hidden();
    let text = ChipTone::Outline
        .label(label.as_str(), k)
        .key(format!("{key}-label"));
    chip(ChipTone::Outline, [mark, text], k)
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .hover_fill(k.c.hover)
}

/// "Also in Library", which opens Library on All skills scrolled to the library skill `id` of
/// the same slug.
fn also_in_library(id: SkillId, k: &Kit) -> El {
    let label = "Also in Library".to_owned();
    outline("plugin-skill-also-in-library", &LIBRARIES, label, k).on_press(
        move |s: &mut State, tx: &mut Tx| {
            reveal(s, &id, tx);
        },
    )
}

/// The skill's SKILL.md with its front matter as a table, once read, or why it can't show.
fn contents(s: &State, id: &PluginId, slug: &str, k: &Kit) -> Option<El> {
    let route = Route::PluginSkill(id.clone(), slug.to_owned());
    let unavailable = |line: &str| {
        let shown = text(line.to_owned()).key("plugin-skill-unavailable");
        shown.font(style::BODY_MD).color(k.c.text_muted)
    };
    Some(match file(s, &route)? {
        PluginFile::Text(source) => {
            skill_file::<State>(&format!("plugin-skill-{id}-{slug}"), source, k)
        }
        PluginFile::TooLarge => unavailable("This file is larger than the 128 KiB preview limit."),
        PluginFile::Missing => unavailable("This skill's SKILL.md is missing."),
    })
}
