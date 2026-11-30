//! The found skills a place page lists (ADR 0036, design U1 to U9): those of the page's place that
//! are not in library, in the skill list's card. A found row is marked Not in library, or Ignored
//! while its slug is ignored. The toolbar ends with how many found skills are not in library,
//! Ignore all, and Import….

mod row;

use super::NativeView;
use super::snapshot_query::{Here, found_here};
use gpui_kit::component::h_flex;
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, px};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{Button, Text};
use std::collections::BTreeSet;

/// The hover group of a found row, whose button shows while it is hovered.
const ROW_GROUP: &str = "found-row";

impl NativeView {
    /// How many of the skills found `here` are not in library, Ignore all, which ignores every one
    /// not ignored yet, those the search hides included, and Import…, which opens the Import
    /// skills dialog with only those (U5, U6); nothing when every one is ignored.
    pub(super) fn found_tools(&self, here: Here<'_>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let offered: Vec<(String, String)> = found_here(&self.snapshot, here)
            .iter()
            .filter(|row| !row.ignored)
            .map(|row| (row.shown.slug.clone(), row.key.to_owned()))
            .collect();
        if offered.is_empty() {
            return None;
        }
        let count = format!("{} not in library", offered.len());
        let only: BTreeSet<String> = offered.iter().map(|(_, key)| key.clone()).collect();
        let ignore_all = Button::new("found-ignore-all")
            .label("Ignore all")
            .ghost()
            .small()
            .tooltip("Ignore every skill not in library here")
            .inactive(self.blocked())
            .on_click(cx.listener(move |view, _, _, cx| view.ignore_found(offered.clone(), cx)));
        let import = Button::new("found-import-all")
            .label("Import…")
            .small()
            .inactive(self.blocked())
            .on_click(cx.listener(move |view, _, window, cx| {
                view.open_import_dialog_for(only.clone(), window, cx);
            }));
        Some(
            h_flex()
                .ml_auto()
                .flex_none()
                .gap(px(space::MD))
                .child(
                    Text::labeled("found-count", count)
                        .level(text::CAPTION)
                        .muted()
                        .tabular(),
                )
                .child(ignore_all)
                .child(import)
                .into_any_element(),
        )
    }
}
