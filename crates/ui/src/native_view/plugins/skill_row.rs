//! A plugin skill's row in a skill list, or its tile in a grid (ADR 0041, L1): the Library row's
//! frame or tile holding its slug, a filled chip naming its plugin, and its description, then the
//! logos of the agents that have the plugin and a chevron, read-only. The chip and the agents open
//! the plugin's page, the rest of the row the plugin skill's page. A plugin Off everywhere draws
//! its skills dimmed. It has no placement area, New chip, folder, or menu.

use super::super::NativeView;
use super::super::library_items::{ITEM_GROUP, row_frame};
use super::super::route::Route;
use super::super::sidebar_row::activate;
use super::super::snapshot_query::PluginEntry;
use super::install_logos;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use skillbinder_design::tokens::{opacity, space, text};
use skillbinder_design::{
    AvatarStack, Chip, ChipVariant, IconSize, Level, SkillCard, Text, icon, tooltip,
};
use skillbinder_proto::Plugin;

impl NativeView {
    /// `entry`'s row at `index` of the card.
    pub(in crate::native_view) fn plugin_skill_row(
        &self,
        entry: &PluginEntry<'_>,
        index: usize,
        last: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover = cx.theme().muted;
        let row = row_frame(owner("plugin-skill-row", entry), ITEM_GROUP, index, last)
            .cursor_pointer()
            .hover(move |row| row.bg(hover))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XXS))
                    .child(title_line(entry, cx))
                    .child(
                        text::CAPTION
                            .apply(div())
                            .min_w_0()
                            .truncate()
                            .text_color(cx.theme().muted_foreground)
                            .when(!entry.active(), |line| line.opacity(opacity::INACTIVE))
                            .child(entry.skill.description.clone()),
                    ),
            )
            .child(agents(entry, cx));
        open_skill(row, entry, cx)
    }

    /// `entry`'s tile in a grid: its title line, two description lines, and the agents in its
    /// footer.
    pub(in crate::native_view) fn plugin_skill_tile(
        &self,
        entry: &PluginEntry<'_>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let card = SkillCard::new(owner("plugin-skill-card", entry))
            .group(ITEM_GROUP)
            .hover(true)
            .title(title_line(entry, cx))
            .description(
                owner("plugin-skill-desc", entry),
                entry.skill.description.clone(),
            )
            .faded(!entry.active())
            .footer(agents(entry, cx));
        open_skill(card, entry, cx)
    }
}

/// An element id naming `entry`'s plugin and slug after `kind`.
fn owner(kind: &str, entry: &PluginEntry<'_>) -> String {
    format!("{kind}-{}-{}", entry.plugin.id, entry.skill.slug)
}

/// Opens the plugin skill's page on click, Enter, or Space.
fn open_skill<E>(element: E, entry: &PluginEntry<'_>, cx: &mut Context<NativeView>) -> AnyElement
where
    E: StatefulInteractiveElement + ParentElement + Styled + IntoElement,
{
    let route = Route::PluginSkill(entry.plugin.id.clone(), entry.skill.slug.clone());
    activate(
        element,
        entry.skill.slug.clone(),
        cx,
        move |view, window, cx| {
            view.navigate(route.clone(), window, cx);
        },
    )
    // The wrapper is the grid item, so it must take the column's width rather than the text's.
    .w_full()
    .min_w_0()
    .into_any_element()
}

/// The slug and the plugin's chip, one line high, dimmed while the plugin is Off everywhere. The
/// slug is plain text, since the row's accessible name reads it.
fn title_line(entry: &PluginEntry<'_>, cx: &mut Context<NativeView>) -> Div {
    let dim = !entry.active();
    let plugin = entry.plugin;
    let chip = div()
        .id(owner("plugin-chip", entry))
        .flex_none()
        .cursor_pointer()
        .when(dim, |chip| chip.opacity(opacity::INACTIVE))
        .tooltip(tooltip(format!("Managed by plugin {}", plugin.name)))
        .on_click(open_plugin(plugin, cx))
        .child(
            Chip::new(ChipVariant::Neutral)
                .child(icon("puzzle").with_size(IconSize::Xs))
                .child(Text::labeled("plugin-name", plugin.name.clone())),
        );
    h_flex()
        .min_w_0()
        .gap(px(space::SM))
        .child(
            text::TITLE_SM
                .apply(div())
                .min_w_0()
                .truncate()
                .when(dim, |slug| slug.opacity(opacity::INACTIVE))
                .child(entry.skill.slug.clone()),
        )
        .child(chip)
}

/// The logos of the agents that have the plugin and a chevron, read-only, which open the plugin.
fn agents(entry: &PluginEntry<'_>, cx: &mut Context<NativeView>) -> AnyElement {
    let theme = cx.theme();
    let (rest, hovered, muted) = (Level::Flat.fill(theme), theme.muted, theme.muted_foreground);
    h_flex()
        .id(owner("plugin-agents", entry))
        .flex_none()
        .gap(px(space::XS))
        .text_color(muted)
        .cursor_pointer()
        .tooltip(tooltip(installed_by(entry.plugin)))
        .on_click(open_plugin(entry.plugin, cx))
        .child(
            AvatarStack::new(install_logos(entry.plugin))
                .ring(rest)
                .hover_ring(ITEM_GROUP, hovered),
        )
        .child(icon("chevron-right").with_size(IconSize::Sm))
        .into_any_element()
}

/// Opens `plugin`'s page, and not the plugin skill's page under it.
fn open_plugin(
    plugin: &Plugin,
    cx: &mut Context<NativeView>,
) -> impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    let route = Route::Plugin(plugin.id.clone());
    cx.listener(move |view, _, window, cx| {
        cx.stop_propagation();
        view.navigate(route.clone(), window, cx);
    })
}

/// "Installed by plugin fstack", with " · Off" when the plugin is Off everywhere.
fn installed_by(plugin: &Plugin) -> String {
    let line = format!("Installed by plugin {}", plugin.name);
    if plugin.on_anywhere() {
        line
    } else {
        format!("{line} · Off")
    }
}

#[cfg(test)]
mod tests {
    use super::installed_by;
    use skillbinder_proto::{Plugin, PluginAgent, PluginId, PluginInstall, PluginSource};

    #[test]
    fn the_agents_tooltip_names_the_plugin_and_says_off_everywhere() {
        let mut plugin = Plugin {
            id: PluginId("fstack".to_owned()),
            name: "fstack".to_owned(),
            description: String::new(),
            source: PluginSource::Local,
            skills: Vec::new(),
            installs: vec![PluginInstall {
                agent: PluginAgent::ClaudeCode,
                version: None,
                off: false,
            }],
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: Vec::new(),
        };
        assert_eq!(installed_by(&plugin), "Installed by plugin fstack");
        plugin.installs[0].off = true;
        assert_eq!(installed_by(&plugin), "Installed by plugin fstack · Off");
    }
}
