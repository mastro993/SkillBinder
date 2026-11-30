//! Add skill (ADR 0007): the small primary button that opens the Add skill picker for a place,
//! and on a place page's header a split button (L7) whose menu holds From library…, which opens
//! the picker too, Import N found…, a separator, and Ignore all found. Import N found… opens the
//! Import skills dialog with only the place's found skills that are not ignored (U6), and Ignore
//! all found ignores every one of them, those the filters hide included (U5); with none, both are
//! disabled. It is inert while a change blocks the app or the workspace's folder is missing.

use super::NativeView;
use super::skill_picker::{Place, Resolved};
use super::snapshot_query::{Here, found_here};
use gpui_kit::{AnyElement, App, Context, IntoElement, WeakEntity, Window};
use skillbinder_design::{Button, MenuItem, SplitButton, icon};
use std::collections::BTreeSet;

/// What Add skill asks of the view drawing it: the native view, or a test's stand-in.
pub(super) trait Adder: Sized + 'static {
    /// Opens the Add skill picker for `place`.
    fn pick(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>);
    /// Opens the Import skills dialog with only the found skills `keys`.
    fn import_only(&mut self, keys: BTreeSet<String>, window: &mut Window, cx: &mut Context<Self>);
    /// Ignores `rows`, each a found skill's slug and its key.
    fn ignore(&mut self, rows: Vec<(String, String)>, cx: &mut Context<Self>);
}

impl Adder for NativeView {
    fn pick(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        self.open_skill_picker(place, window, cx);
    }

    fn import_only(&mut self, keys: BTreeSet<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_import_dialog_for(keys, window, cx);
    }

    fn ignore(&mut self, rows: Vec<(String, String)>, cx: &mut Context<Self>) {
        self.ignore_found(rows, cx);
    }
}

/// Why Add skill does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Inert {
    /// The workspace's folder is missing, which its tooltip says.
    Missing,
    /// A change blocks the app.
    Blocked,
}

impl NativeView {
    /// Add skill opening the picker for `place`, as a place page's empty state shows it.
    pub(super) fn add_skill_button(
        &self,
        place: Place,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        add_button(id, self.add_inert(&place))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.pick(place.clone(), window, cx);
            }))
            .into_any_element()
    }

    /// Add skill as the split button of `place`'s header.
    pub(super) fn add_skill_split(&self, place: Place, cx: &mut Context<Self>) -> AnyElement {
        let offered = self.offered_here(&place);
        let inert = self.add_inert(&place);
        add_split(place, offered, inert, cx).into_any_element()
    }

    fn add_inert(&self, place: &Place) -> Option<Inert> {
        let missing = match place {
            Place::Workspace(id) => self.workspace(id).is_some_and(|w| w.missing),
            Place::Agent(_) | Place::Universal => false,
        };
        if missing {
            Some(Inert::Missing)
        } else {
            self.blocked().then_some(Inert::Blocked)
        }
    }

    /// The slug and key of each skill found in `place` that is not ignored.
    fn offered_here(&self, place: &Place) -> Vec<(String, String)> {
        let rows = match Resolved::of(&self.snapshot, place) {
            Some(Resolved::Workspace { workspace, .. }) => {
                found_here(&self.snapshot, Here::Workspace(&workspace.id))
            }
            Some(Resolved::Agents { ids, .. }) => found_here(&self.snapshot, Here::Agents(&ids)),
            None => Vec::new(),
        };
        rows.iter()
            .filter(|row| !row.ignored)
            .map(|row| (row.shown.slug.clone(), row.key.to_owned()))
            .collect()
    }
}

/// The small primary Add skill button `id`, disabled while `inert`.
fn add_button(id: &'static str, inert: Option<Inert>) -> Button {
    let button = Button::new(id)
        .label("Add skill")
        .small()
        .primary()
        .icon(icon("plus"))
        .inactive(inert.is_some());
    match inert {
        Some(Inert::Missing) => button.tooltip("The workspace folder is missing."),
        Some(Inert::Blocked) | None => button,
    }
}

/// Add skill for `place` as a split button, whose menu imports or ignores the found skills
/// `offered`, each a slug and its key.
pub(super) fn add_split<V: Adder>(
    place: Place,
    offered: Vec<(String, String)>,
    inert: Option<Inert>,
    cx: &mut Context<V>,
) -> SplitButton {
    let picked = place.clone();
    let action =
        add_button("add-skill", inert).on_click(cx.listener(move |view, _, window, cx| {
            view.pick(picked.clone(), window, cx);
        }));
    let view = cx.entity().downgrade();
    SplitButton::new("add-skill-split", action)
        .inactive(inert.is_some())
        .menu("More ways to add", move |_, _| {
            let found = !offered.is_empty();
            let label = if found {
                format!("Import {} found…", offered.len())
            } else {
                "Import found…".to_owned()
            };
            let keys: BTreeSet<String> = offered.iter().map(|(_, key)| key.clone()).collect();
            let (place, rows) = (place.clone(), offered.clone());
            vec![
                MenuItem::new("add-from-library", "From library…")
                    .icon("libraries")
                    .on_select(on(&view, move |view, window, cx| {
                        view.pick(place.clone(), window, cx);
                    })),
                MenuItem::new("add-import-found", label)
                    .icon("import")
                    .disabled(!found)
                    .on_select(on(&view, move |view, window, cx| {
                        view.import_only(keys.clone(), window, cx);
                    })),
                MenuItem::separator(),
                MenuItem::new("add-ignore-found", "Ignore all found")
                    .disabled(!found)
                    .on_select(on(&view, move |view, _, cx| view.ignore(rows.clone(), cx))),
            ]
        })
}

/// A menu row's action: `act` on `view`, if it is still there.
fn on<V: Adder>(
    view: &WeakEntity<V>,
    act: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let view = view.clone();
    move |window, cx| {
        let _ = view.update(cx, |view, cx| act(view, window, cx));
    }
}

#[cfg(test)]
mod tests;
