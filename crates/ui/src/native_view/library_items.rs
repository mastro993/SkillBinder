//! Library skills as rows inside one card, or as grid tiles on their own surfaces. Each shows its
//! name, its update, drift, and validation glyphs, its folder as a tag while Library lists every
//! skill, and its description, then what [`RowEnd`] says: on Library where the skill is on, on a
//! workspace's page the agents it is held for there and its Delete button, and on an agent's page
//! its Delete button.

use super::agent_page::AgentPageRow;
use super::library_copies::Placement;
use super::library_drift::drift_glyph;
use super::library_places::Spot;

use super::library_validation::validation_glyph;
use super::sidebar_row::{activate, with_menu};
use super::snapshot_query::SkillPlaces;
use super::workspace_page::{WorkspaceRow, edited_mark, workspace_marks};
use super::{NativeView, Route};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, Context, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, canvas, div, prelude::FluentBuilder, px,
};
use skillbinder_design::library::{
    DIVIDER_INSET, ROW_GAP, ROW_MIN_HEIGHT, ROW_PADDING_X, ROW_PADDING_Y,
};
use skillbinder_design::tokens::{opacity, space, text};
use skillbinder_design::{
    Chip, ChipVariant, Level, Separator, SkillCard, Status, StatusGlyph, Surface, Text, tooltip,
};
use skillbinder_proto::{Plugin, Skill, SkillDetails, SkillId};

/// The hover group of a row or tile, whose dashed `+` shows while it is hovered.
pub(super) const ITEM_GROUP: &str = "skill-item";
/// Opacity of an inactive skill's name, tag, and description.
const DIM: f32 = opacity::INACTIVE;

/// One Library skill with its details, folder, and copies.
pub(super) struct SkillItem<'a> {
    pub skill: &'a Skill,
    /// The skill's description and validation; `None` while the snapshot has none.
    pub details: Option<&'a SkillDetails>,
    /// The skill's folder, shown while Library lists every skill.
    pub folder: Option<&'a str>,
    /// The skill's source has a newer version.
    pub update: bool,
    /// The skill's content differs from its record, so it shows a warning glyph.
    pub drifted: bool,
    /// Where the skill's copies stand; `None` while it has none.
    pub placement: Option<&'a Placement>,
    /// The plugins that ship the skill's slug too, by name: Library and an agent's page mark it
    /// "Also in <plugin>" (L2).
    pub plugins: &'a [&'a Plugin],
    pub end: RowEnd<'a>,
}

/// What a row or tile shows at its end. Every use matches it exhaustively, so a new kind of row
/// fails to compile until it is drawn.
pub(super) enum RowEnd<'a> {
    /// Library: where the skill is on, which opens the popover that changes it.
    Places(SkillPlaces<'a>),
    /// A workspace's page: the agents the workspace holds the skill for, and Delete.
    Workspace(WorkspaceRow<'a>),
    /// An agent's or Universal's page: Delete, and no menu.
    Agent(AgentPageRow<'a>),
}

impl SkillItem<'_> {
    fn name(&self) -> String {
        self.skill.id.to_string()
    }

    fn description(&self) -> &str {
        self.details
            .map_or("", |details| details.description.as_str())
    }

    /// An inactive skill on Library draws its text dimmed.
    fn dimmed(&self) -> bool {
        match &self.end {
            RowEnd::Places(places) => !places.is_active(),
            RowEnd::Workspace(_) | RowEnd::Agent(_) => false,
        }
    }

    /// The copies that are not applied, or ask, or were not removed.
    fn unsettled(&self) -> usize {
        self.placement
            .map_or(0, |placement| placement.unsettled.len())
    }
}

impl NativeView {
    /// A row of the list card: name and one description line, with its end at the trailing
    /// edge.
    pub(super) fn skill_row(
        &self,
        item: &SkillItem<'_>,
        index: usize,
        last: bool,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let owner = format!("skill-row-{}", item.skill.id);
        let hover = cx.theme().muted;
        let row = row_frame(owner.clone(), ITEM_GROUP, index, last)
            .cursor_pointer()
            .hover(move |row| row.bg(hover))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XXS))
                    .child(self.title_line(item, cx))
                    .child(description(item, cx)),
            )
            .child(self.row_end(item, Spot::Row { narrow }, cx));
        frame(self, row, item, owner, cx)
    }

    /// A grid tile: name, two description lines, then its end in the footer. A `narrow` tile has
    /// no room for a workspace's name, so one chip counts the workspaces.
    pub(super) fn skill_card(
        &self,
        item: &SkillItem<'_>,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let owner = format!("skill-card-{}", item.skill.id);
        let card = SkillCard::new(owner.clone())
            .group(ITEM_GROUP)
            .hover(true)
            .title(self.title_line(item, cx))
            .description(
                format!("desc-{}", item.name()),
                item.description().to_owned(),
            )
            .faded(item.dimmed())
            .footer(self.row_end(item, Spot::Tile { narrow }, cx));
        frame(self, card, item, owner, cx)
    }

    /// The name with its glyphs, "Also in <plugin>", and folder tag, one line high. The name is
    /// plain text, since the row's accessible name reads it.
    fn title_line(&self, item: &SkillItem<'_>, cx: &mut Context<Self>) -> Div {
        let dim = item.dimmed();
        // A skill's name, whose line sets a row's and a tile's height.
        let slug = text::TITLE_SM
            .apply(div())
            .min_w_0()
            .truncate()
            .when(dim, |slug| slug.opacity(DIM))
            .child(item.name());
        h_flex()
            .min_w_0()
            .gap(px(space::SM))
            .child(slug)
            .children(name_marks(item, cx))
            .children(also_in(item, cx))
            .when_some(item.folder, |line, folder| {
                line.child(folder_tag(folder.to_owned(), dim))
            })
    }

    /// The end of a row or tile: where the skill is on, or the workspace's agents and Delete.
    fn row_end(&self, item: &SkillItem<'_>, spot: Spot, cx: &mut Context<Self>) -> AnyElement {
        match &item.end {
            RowEnd::Places(places) => {
                let unsettled = item.unsettled();
                h_flex()
                    .flex_none()
                    .items_center()
                    .gap(px(space::MD))
                    .when(unsettled > 0, |end| {
                        end.child(self.unsettled_glyph(&item.skill.id, unsettled, cx))
                    })
                    .child(self.place_trigger(places, spot, cx))
                    .into_any_element()
            }
            RowEnd::Workspace(row) => self.workspace_row_end(item, row, cx),
            RowEnd::Agent(row) => self.agent_row_end(item, row, cx),
        }
    }
}

/// Opens the skill's page on click or Enter, and, except on an agent's page, its menu on
/// right-click. While the skill's popover is open, the row records where it was painted, so the
/// popover can open above it.
fn frame<E>(
    view: &NativeView,
    element: E,
    item: &SkillItem<'_>,
    owner: String,
    cx: &mut Context<NativeView>,
) -> AnyElement
where
    E: StatefulInteractiveElement + ParentElement + Styled + IntoElement,
{
    let id = item.skill.id.clone();
    let route = Route::Skill(id.clone());
    let element = element.when_some(view.open_popover_cells(&id), |element, cells| {
        element.child(
            canvas(
                move |bounds, _, _| cells.item.set(Some(bounds)),
                |_, (), _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    });
    let element = activate(element, item.name(), cx, move |view, window, cx| {
        view.navigate(route.clone(), window, cx);
    });
    match item.end {
        RowEnd::Agent(_) => element,
        RowEnd::Places(_) | RowEnd::Workspace(_) => {
            with_menu(element, owner, true, view, cx, move |view, _, cx| {
                view.skill_menu(&id, cx)
            })
        }
    }
    // The wrapper is the grid item, so it must take the column's width rather than the text's.
    .w_full()
    .min_w_0()
    .into_any_element()
}

/// A row of the list card, `id`, in hover group `group`, at `index`: every row but the first
/// draws a divider above it, and the first and last round their outer corners so a hover fill
/// follows the card's.
pub(super) fn row_frame(
    id: String,
    group: &'static str,
    index: usize,
    last: bool,
) -> gpui_kit::Stateful<Div> {
    let inner = px(Surface::new(Level::Flat).inner_radius());
    div()
        .id(id)
        .group(group)
        .relative()
        .flex()
        .items_center()
        .gap(px(ROW_GAP))
        .w_full()
        .min_h(px(ROW_MIN_HEIGHT))
        .px(px(ROW_PADDING_X))
        .py(px(ROW_PADDING_Y))
        .when(index == 0, |row| row.rounded_t(inner))
        .when(last, |row| row.rounded_b(inner))
        .when(index > 0, |row| row.child(divider()))
}

/// A hairline at the top of every row but the first, inset from both card edges so it starts
/// where the name starts.
fn divider() -> AnyElement {
    Separator::horizontal()
        .inset(DIVIDER_INSET)
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .into_any_element()
}

/// The marks after a skill's name, for its update, New, drift, and validation, then on a
/// workspace's page its overlap and edited marks, and on an agent's page its edited mark.
fn name_marks(item: &SkillItem<'_>, cx: &App) -> Vec<AnyElement> {
    let id = &item.skill.id;
    let marks = [
        item.update.then(|| update_glyph(id)),
        item.skill.new.then(|| new_chip(id)),
        item.drifted.then(|| drift_glyph(id)),
        validation_glyph(id, item.details),
    ]
    .into_iter()
    .flatten();
    match &item.end {
        RowEnd::Places(_) => marks.collect(),
        RowEnd::Workspace(row) => marks.chain(workspace_marks(id, row, cx)).collect(),
        RowEnd::Agent(row) => marks
            .chain(row.edited.then(|| edited_mark(id, row.name, cx)))
            .collect(),
    }
}

/// The outline mark "Also in caveman" of a library skill whose slug a plugin ships too, on
/// Library and an agent's page, which list both rows (L2): it names the first plugin by name, its
/// tooltip every one, and it opens the first plugin's page rather than the skill's.
fn also_in(item: &SkillItem<'_>, cx: &mut Context<NativeView>) -> Option<AnyElement> {
    match item.end {
        RowEnd::Places(_) | RowEnd::Agent(_) => {}
        RowEnd::Workspace(_) => return None,
    }
    let first = item.plugins.first()?;
    let names: Vec<&str> = item
        .plugins
        .iter()
        .map(|plugin| plugin.name.as_str())
        .collect();
    let route = Route::Plugin(first.id.clone());
    let mark = div()
        .id(format!("also-in-{}", item.skill.id))
        .flex_none()
        .cursor_pointer()
        .tooltip(tooltip(also_in_plugins(&names)))
        .on_click(cx.listener(move |view, _, window, cx| {
            cx.stop_propagation();
            view.navigate(route.clone(), window, cx);
        }))
        .child(Chip::new(ChipVariant::Outline).child(Text::labeled(
            format!("also-in-{}-label", item.skill.id),
            format!("Also in {}", first.name),
        )));
    Some(mark.into_any_element())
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

/// A skill's folder, a neutral chip whose text is `tag`. A dimmed tag fades on a wrapper, since
/// Kit's tag raises its own opacity under the pointer.
fn folder_tag(folder: String, dim: bool) -> impl IntoElement {
    div()
        .flex_none()
        .when(dim, |tag| tag.opacity(DIM))
        .child(Chip::new(ChipVariant::Neutral).child(Text::labeled("tag", folder)))
}

/// The accent "New" chip of a skill installed and not yet activated or opened. It keeps full
/// opacity on a dimmed row.
pub(super) fn new_chip(id: &SkillId) -> AnyElement {
    Chip::new(ChipVariant::Accent)
        .child(Text::labeled(format!("new-{id}"), "New"))
        .into_any_element()
}

/// The glyph of a skill whose source has an update. It keeps full opacity on a dimmed row.
pub(super) fn update_glyph(id: &SkillId) -> AnyElement {
    StatusGlyph::new(
        format!("update-{id}"),
        Status::Info,
        "upload-circle",
        "Update available",
    )
    .into_any_element()
}

/// A row's description, muted on one line, dimmed on an inactive skill.
fn description(item: &SkillItem<'_>, cx: &App) -> impl IntoElement {
    text::CAPTION
        .apply(div().id(format!("desc-{}", item.name())))
        .min_w_0()
        .text_color(cx.theme().muted_foreground)
        .when(item.dimmed(), |text| text.opacity(DIM))
        .truncate()
        .child(item.description().to_owned())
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
