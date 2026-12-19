//! Found skills: the not-in-library candidates grouped into one skill per key, each with its
//! versions, and how a version reads in a list.

use super::super::NativeView;
use super::super::import_review::replaced_in;
use super::super::library_dates as dates;
use super::ImportDialog;
use super::found::location_label;
use super::list::Row;
use chrono::Utc;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, radio::Radio, tag::Tag, v_flex};
use gpui_kit::{
    AnyElement, App, Context, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use skillbinder_design::tokens::{space, text};
use skillbinder_design::{Button, Notice, Status, icon};
use skillbinder_proto::{AppSnapshot, Candidate, ValidationStatus};

/// Whether a version can be imported: it is not blocked and has files.
fn importable(version: &Candidate) -> bool {
    version.validation != ValidationStatus::Blocked && version.file_count > 0
}

/// A version's radio label: when it was modified, then Invalid or Blocked (D4).
fn version_label(version: &Candidate) -> String {
    let modified = version
        .modified
        .and_then(dates::from_unix)
        .map(|time| format!("Modified {}", dates::relative(time, Utc::now())));
    let status = match version.validation {
        ValidationStatus::Valid | ValidationStatus::Warning => None,
        ValidationStatus::Invalid => Some("Invalid".to_owned()),
        ValidationStatus::Blocked => Some("Blocked".to_owned()),
    };
    [
        Some(modified.unwrap_or_else(|| "Modified at an unknown time".to_owned())),
        status,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

/// A version's locations as "directory · readers", its size, and its validation messages.
fn version_details(version: &Candidate, snapshot: &AppSnapshot, cx: &App) -> AnyElement {
    text::CAPTION
        .apply(v_flex())
        .min_w_0()
        .gap(px(space::XXS))
        .text_color(cx.theme().muted_foreground)
        .child(
            h_flex()
                .min_w_0()
                .flex_wrap()
                .gap_x(px(space::LG))
                .children(version.locations.iter().map(|location| {
                    div()
                        .min_w_0()
                        .truncate()
                        .child(location_label(location, snapshot))
                }))
                .child(format!(
                    "{} files · {} bytes",
                    version.file_count, version.total_bytes
                )),
        )
        .children(messages(version))
        .into_any_element()
}

/// A version's validation messages, a blocking one in the danger tone.
fn messages(version: &Candidate) -> impl Iterator<Item = AnyElement> + '_ {
    version.messages.iter().enumerate().map(|(index, message)| {
        let status = if message.status == ValidationStatus::Blocked {
            Status::Danger
        } else {
            Status::Warning
        };
        warning(("validation", index), message.message.clone(), status)
    })
}

/// A notice of `text` in `status`'s tone.
fn warning(id: impl Into<ElementId>, text: String, status: Status) -> AnyElement {
    Notice::new(id, text).status(status).into_any_element()
}

impl NativeView {
    /// A row's versions: one version's details and replacements, or the "N versions" disclosure
    /// that opens a radio per version.
    pub(super) fn row_versions(
        &self,
        state: &ImportDialog,
        row: &Row<'_>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let snapshot = &self.snapshot;
        let versions = &row.skill.versions;
        let shown = row.shown();
        let replaced = self.replacements(row);
        let replaced = || {
            replaced
                .iter()
                .enumerate()
                .map(|(index, line)| warning(("replaces", index), line.clone(), Status::Warning))
        };
        if versions.len() == 1 {
            return v_flex()
                .gap(px(space::XXS))
                .children(shown.map(|version| version_details(version, snapshot, cx)))
                .children(replaced())
                .into_any_element();
        }
        let key = row.key().to_owned();
        let expanded = state.expanded.contains(&key);
        let toggled = key.clone();
        let toggle = Button::new(format!("import-versions-{key}"))
            .label(format!("{} versions", versions.len()))
            .icon(icon(if expanded {
                "arrow-down"
            } else {
                "chevron-right"
            }))
            .ghost()
            .small()
            .on_click(cx.listener(move |view, _, _, cx| {
                cx.stop_propagation();
                let key = toggled.clone();
                view.edit_import(
                    |dialog| {
                        if !dialog.expanded.remove(&key) {
                            dialog.expanded.insert(key);
                        }
                    },
                    cx,
                );
            }));
        let mut list = v_flex()
            .id(format!("import-versions-list-{key}"))
            .gap(px(space::SM))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(h_flex().child(toggle));
        if !expanded {
            let messages: Vec<AnyElement> =
                shown.map_or(Vec::new(), |version| messages(version).collect());
            return list
                .children(messages)
                .children(replaced())
                .into_any_element();
        }
        let chosen = state
            .choices
            .get(&key)
            .or(row.item.map(|item| &item.candidate_id));
        let locked = state.choosing.is_some() || state.refreshing();
        for &version in versions {
            let weak = cx.entity().downgrade();
            let (key, id) = (key.clone(), version.id.clone());
            let radio = Radio::new(format!("import-version-{}", version.id))
                .checked(chosen == Some(&version.id))
                .label(version_label(version))
                .small()
                .disabled(locked || !importable(version))
                .on_click(move |_, _, cx| {
                    let (key, id) = (key.clone(), id.clone());
                    let _ = weak.update(cx, |view, cx| view.choose_import_version(key, id, cx));
                });
            let planned = row.item.is_some_and(|item| item.candidate_id == version.id);
            list = list.child(
                v_flex()
                    .gap(px(space::XXS))
                    .child(
                        h_flex().gap(px(space::MD)).child(radio).children(
                            version
                                .matches_source
                                .then(|| Tag::secondary().small().child("Matches source")),
                        ),
                    )
                    .child(
                        v_flex()
                            .pl(px(space::XXL))
                            .gap(px(space::XXS))
                            .child(version_details(version, snapshot, cx))
                            .when(planned, |details| details.children(replaced())),
                    ),
            );
        }
        list.into_any_element()
    }

    /// "Replaces the copy in <place>." for each copy the planned version replaces.
    fn replacements(&self, row: &Row<'_>) -> Vec<String> {
        let snapshot = &self.snapshot;
        row.item.map_or(Vec::new(), |item| {
            item.replaces
                .iter()
                .map(|directory| {
                    let place = replaced_in(
                        directory,
                        &snapshot.agents,
                        &snapshot.workspaces,
                        &snapshot.home,
                    );
                    format!("Replaces the copy in {place}.")
                })
                .collect()
        })
    }
}
