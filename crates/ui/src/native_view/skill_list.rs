//! One skill list for Library and the place pages (ADR 0042): the page's profile says what it
//! lists and offers, and one renderer draws its fixed toolbar, its list or grid, and its empty
//! state inside [`toolbar_page`](super::toolbar_page). When the search or a filter keeps nothing,
//! the page reads "No skills match" with Clear filters; a page with nothing to list shows its own
//! empty state, Library's under its toolbar and a place page's in place of it.

mod entries;
mod toolbar;

pub(super) use entries::grid_columns;

use super::NativeView;
use super::library_copies::AgentRow;
use super::plugins::read_error;
use super::skill_picker::Place;
use super::snapshot_query::{Blank, LibraryFilter, ListQuery, PlaceFilter, Places, skill_list};
use gpui_kit::component::v_flex;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, px,
};
use skillbinder_design::page::GAP;
use skillbinder_design::{Button, EmptyState};
use skillbinder_proto::{Folder, Workspace};

/// The page a skill list is drawn for. Every match on it is exhaustive, so a new page fails to
/// compile until it says what it shows.
pub(crate) enum ListProfile<'a> {
    /// Library, on one folder's tab or on All skills.
    Library { folder: Option<&'a Folder> },
    /// A workspace's page.
    Workspace(&'a Workspace),
    /// An agent's or Universal's page: its Agents row, and each of your agents reading its
    /// directory.
    Agents {
        place: Place,
        row: AgentRow,
        ids: Vec<String>,
    },
}

impl ListProfile<'_> {
    /// The card's first line while nothing is on there and nothing is searched (U9): "No skills on
    /// in <place>", with " · No agents here yet" for a workspace that uses no agent. Library has
    /// none.
    pub(crate) fn nothing_on(&self) -> Option<String> {
        match self {
            Self::Library { .. } => None,
            Self::Workspace(workspace) => {
                let line = format!("No skills on in {}", workspace.name);
                Some(if workspace.dirs.is_empty() {
                    format!("{line} · No agents here yet")
                } else {
                    line
                })
            }
            Self::Agents { row, .. } => Some(format!("No skills on in {}", row.name)),
        }
    }

    /// The workspace whose page this is.
    pub(crate) fn workspace(&self) -> Option<&Workspace> {
        match self {
            Self::Workspace(workspace) => Some(workspace),
            Self::Library { .. } | Self::Agents { .. } => None,
        }
    }
}

impl NativeView {
    /// `profile`'s page: its notes and its list under its toolbar, or a place page's own empty
    /// state while it has nothing to list.
    pub(super) fn render_skill_list(
        &self,
        profile: &ListProfile<'_>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let search = self.search.read(cx).value().trim().to_lowercase();
        let places = Places::new(&self.snapshot);
        let active = self.active_preset_id();
        let query = ListQuery {
            search: &search,
            library: self.library_filter,
            place: self.place_filter,
            keep: self.place_popover.as_ref().map(|popover| &popover.skill),
        };
        let model = skill_list(&self.snapshot, &places, profile, active.as_ref(), query);
        let content = v_flex()
            .id("skill-list-scroll")
            .on_scroll(cx.listener(|view, _, window, cx| {
                view.close_place_popover(window, cx);
            }))
            .gap(px(GAP))
            .children(self.list_notes(profile, cx));
        let (toolbar, body) = match (model.blank(), profile) {
            (None, _) => (
                true,
                self.list_entries(profile, &model, &places, active.as_ref(), window, cx),
            ),
            (Some(Blank::NoMatch), _) => (true, self.list_no_match(profile, cx)),
            (Some(Blank::Nothing), ListProfile::Library { folder }) => {
                (true, self.library_nothing(*folder, cx))
            }
            (Some(Blank::Nothing), ListProfile::Workspace(workspace)) => {
                (false, self.empty_workspace(workspace, cx))
            }
            (Some(Blank::Nothing), ListProfile::Agents { place, row, .. }) => {
                (false, self.empty_agent(place, row, cx))
            }
        };
        let toolbar = toolbar.then(|| self.list_toolbar(&model, window, cx));
        self.toolbar_page(
            toolbar,
            content.child(body),
            "skill-list-scrollbar",
            window,
            cx,
        )
    }

    /// The notes above the list: on All skills each plugin agent whose records can't be read,
    /// then while the active preset holds no skill on Library, or the workspace's folder is
    /// missing, then the last Update all's outcome.
    fn list_notes(&self, profile: &ListProfile<'_>, cx: &Context<Self>) -> Vec<AnyElement> {
        let unread = match profile {
            ListProfile::Library { folder: None } => self.snapshot.plugins.errors.as_slice(),
            ListProfile::Library { folder: Some(_) }
            | ListProfile::Workspace(_)
            | ListProfile::Agents { .. } => &[],
        };
        let note = match profile {
            ListProfile::Library { .. } => self.empty_scope_note(),
            ListProfile::Workspace(workspace) => {
                workspace.missing.then(super::workspace_page::missing_note)
            }
            ListProfile::Agents { .. } => None,
        };
        unread
            .iter()
            .map(|(agent, error)| read_error(*agent, error))
            .chain(note)
            .chain(self.render_update_outcome(cx))
            .collect()
    }

    /// "No skills match" with Clear filters, which clears the search and sets the page's filters
    /// to All with Updates off, keeping Library's folder tab.
    fn list_no_match(&self, profile: &ListProfile<'_>, cx: &mut Context<Self>) -> AnyElement {
        let library = match profile {
            ListProfile::Library { .. } => true,
            ListProfile::Workspace(_) | ListProfile::Agents { .. } => false,
        };
        let clear = Button::new("skill-list-clear-filters")
            .label("Clear filters")
            .small()
            .on_click(cx.listener(move |view, _, window, cx| {
                if library {
                    view.library_filter = LibraryFilter::default();
                } else {
                    view.place_filter = PlaceFilter::default();
                }
                view.search
                    .update(cx, |input, cx| input.set_value("", window, cx));
                cx.notify();
            }));
        EmptyState::new("skill-list-no-match", "No skills match")
            .icon("search")
            .action(clear)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
