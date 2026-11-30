//! A found skill's row in a page's list (U3, U4, U7), or its tile in a grid (A4): the Library
//! row's frame or tile, but not a link, since a found skill has no page. It reads the slug with its validation glyph and a Not in
//! library chip, or for an ignored skill an Ignored chip with the slug and description dimmed;
//! then the description and a muted mono line naming where it was found. It ends with Ignore and
//! Import…, or Stop ignoring, shown while the row is hovered or a button holds focus.

use super::super::NativeView;
use super::super::ignore_actions::flash_overlay;
use super::super::library_items::row_frame;
use super::super::library_validation::found_glyph;
use super::super::snapshot_query::FoundRow;
use super::ROW_GROUP;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use skillbinder_design::tokens::{opacity, space, text};
use skillbinder_design::{Button, Chip, ChipVariant, SkillCard, Text};
use skillbinder_proto::Workspace;
use std::collections::BTreeSet;

impl NativeView {
    /// `row` at `index` of the card: on a `workspace`'s page its line names the directories
    /// holding the skill, then on every page the other places it was found in. It flashes once
    /// when Stop ignoring brought it back.
    pub(in crate::native_view) fn found_row(
        &self,
        workspace: Option<&Workspace>,
        row: &FoundRow<'_>,
        index: usize,
        last: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dim = dimmer(row);
        let line = self.found_line(workspace, row);
        row_frame(format!("found-row-{}", row.key), ROW_GROUP, index, last)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XXS))
                    .child(found_title(row))
                    .child(
                        dim(text::CAPTION.apply(div()).min_w_0().truncate())
                            .text_color(cx.theme().muted_foreground)
                            .child(found_description(row)),
                    )
                    .children(line.map(where_line)),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(space::XS))
                    .children(self.found_actions(row, cx)),
            )
            .children(self.found_flash(row, cx))
            .into_any_element()
    }

    /// `row`'s tile in a grid (A4): its title line, its description, and a footer of its line
    /// and its buttons, shown while the tile is hovered or a button holds focus. Not a link.
    pub(in crate::native_view) fn found_tile(
        &self,
        workspace: Option<&Workspace>,
        row: &FoundRow<'_>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let footer = h_flex()
            .w_full()
            .min_w_0()
            .gap(px(space::SM))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .children(self.found_line(workspace, row).map(where_line)),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(space::XS))
                    .children(self.found_actions(row, cx)),
            );
        SkillCard::new(format!("found-tile-{}", row.key))
            .group(ROW_GROUP)
            .title(found_title(row))
            .description(format!("found-desc-{}", row.key), found_description(row))
            .faded(row.ignored)
            .footer(footer)
            .children(self.found_flash(row, cx))
            .into_any_element()
    }

    /// The muted mono line naming where `row` was found: on a `workspace`'s page the directories
    /// holding it there, then on every page the other places it was found in.
    fn found_line(&self, workspace: Option<&Workspace>, row: &FoundRow<'_>) -> Option<String> {
        let also = row.also_in(&self.snapshot);
        let line: Vec<String> = workspace
            .map(|workspace| row.dirs_in(workspace).join(", "))
            .filter(|dirs| !dirs.is_empty())
            .into_iter()
            .chain((!also.is_empty()).then(|| format!("Also found in {}", also.join(", "))))
            .collect();
        (!line.is_empty()).then(|| line.join(" · "))
    }

    /// The flash once Stop ignoring brought `row` back.
    fn found_flash(&self, row: &FoundRow<'_>, cx: &Context<Self>) -> Option<AnyElement> {
        self.found_flash
            .as_ref()
            .filter(|flash| flash.flashes(Some(row.key)))
            .map(|flash| flash_overlay(flash, cx))
    }

    /// Ignore and Import… (U4), or Stop ignoring for an ignored skill (U7), each revealed while
    /// the row is hovered or it holds keyboard focus.
    fn found_actions(&self, row: &FoundRow<'_>, cx: &mut Context<Self>) -> Vec<Button> {
        let (slug, key) = (row.shown.slug.clone(), row.key.to_owned());
        let buttons = if row.ignored {
            vec![
                Button::new(format!("found-stop-ignoring-{key}"))
                    .label("Stop ignoring")
                    .accessibility_label(format!("Stop ignoring {slug}"))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.stop_ignoring(slug.clone(), key.clone(), false, cx);
                    })),
            ]
        } else {
            let only = BTreeSet::from([key.clone()]);
            vec![
                Button::new(format!("found-ignore-{key}"))
                    .label("Ignore")
                    .ghost()
                    .accessibility_label(format!("Ignore {slug}"))
                    .tooltip("Ignore everywhere: never offered for import")
                    .on_click(cx.listener({
                        let (slug, key) = (slug.clone(), key.clone());
                        move |view, _, _, cx| {
                            view.ignore_found(vec![(slug.clone(), key.clone())], cx);
                        }
                    })),
                Button::new(format!("found-import-{key}"))
                    .label("Import…")
                    .accessibility_label(format!("Import {slug}"))
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.open_import_dialog_for(only.clone(), window, cx);
                    })),
            ]
        };
        buttons
            .into_iter()
            .map(|button| {
                button
                    .small()
                    .inactive(self.blocked())
                    .opacity(0.)
                    .group_hover(ROW_GROUP, |style| style.opacity(1.))
                    .focus_visible(|style| style.opacity(1.))
            })
            .collect()
    }
}

/// Dims an ignored skill's slug and description.
fn dimmer(row: &FoundRow<'_>) -> impl Fn(Div) -> Div {
    let ignored = row.ignored;
    move |element| element.when(ignored, |el| el.opacity(opacity::INACTIVE))
}

/// The slug with its validation glyph and a Not in library chip, or Ignored with the slug dimmed.
fn found_title(row: &FoundRow<'_>) -> Div {
    let (label, variant) = if row.ignored {
        ("Ignored", ChipVariant::Neutral)
    } else {
        ("Not in library", ChipVariant::Outline)
    };
    h_flex()
        .min_w_0()
        .gap(px(space::SM))
        .child(
            dimmer(row)(text::TITLE_SM.apply(div()).min_w_0().truncate())
                .child(row.shown.slug.clone()),
        )
        .children(found_glyph(row.shown))
        .child(Chip::new(variant).child(Text::labeled("tag", label)))
}

/// The description, or "No description".
fn found_description(row: &FoundRow<'_>) -> String {
    match row.shown.description.as_str() {
        "" => "No description".to_owned(),
        description => description.to_owned(),
    }
}

/// Where a found skill was found, in muted mono.
fn where_line(line: String) -> Text {
    Text::labeled("where", line)
        .level(text::MONO_SM)
        .muted()
        .min_w_0()
        .truncate()
}
