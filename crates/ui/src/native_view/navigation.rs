use gpui_kit::{Context, Window};
use skillbinder_proto::*;

use super::NativeView;
use super::library::LibraryTab;
use super::route::{self, Route};

impl NativeView {
    /// Opens `route` and records the current one for Back.
    pub(super) fn navigate(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        if self.route != route {
            self.history.push(self.route.clone());
        }
        self.show(route, window, cx);
    }

    pub(super) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(route) = self.history.back(self.route.clone()) {
            self.show(route, window, cx);
        }
    }

    pub(super) fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(route) = self.history.forward(self.route.clone()) {
            self.show(route, window, cx);
        }
    }

    /// Shows `route` without touching history; a deleted skill's page opens Library, and other
    /// pages follow [`route::fallback`].
    pub(super) fn show(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        let skill_exists = |id: &SkillId| {
            self.snapshot
                .library
                .as_ref()
                .is_some_and(|library| library.library.skills.iter().any(|s| &s.id == id))
        };
        let requested = route.clone();
        let route = match route {
            Route::Skill(id) if !skill_exists(&id) => Route::Library,
            route => route::fallback(&self.snapshot, route),
        };
        if self.route != route {
            self.leave_page();
            for search in [&self.search, &self.plugin_search] {
                search.update(cx, |input, cx| input.set_value("", window, cx));
            }
            self.explore.leave(window, cx);
            self.settings.leave(window, cx);
            if let Route::Skill(id) = &route {
                self.load_skill(id.clone(), cx);
                if self.is_new(id) {
                    self.client.mark_seen(id.clone());
                }
            }
            self.load_plugin_file(&route, cx);
            self.plugin_rows.open(&route, &self.snapshot);
            if route == Route::Explore {
                self.client.explore_opened();
            }
            if route == Route::Settings {
                self.read_command_line(cx);
                self.read_mcp_clients(cx);
            }
        }
        self.route = route;
        self.follow_plugin_fallback(&requested);
        self.error = None;
        cx.notify();
    }

    /// Shows Library's Plugins tab when a plugin page that was `from` fell back to Library.
    pub(super) fn follow_plugin_fallback(&mut self, from: &Route) {
        if matches!(from, Route::Plugin(_) | Route::PluginSkill(..)) && self.route == Route::Library
        {
            self.library_tab = LibraryTab::Plugins;
        }
    }

    /// Drops the shown page's transient state, including a scrollbar drag, and scrolls the next
    /// page to its top.
    pub(super) fn leave_page(&mut self) {
        self.preview = None;
        self.plugin_file = None;
        self.update_outcome = None;
        self.found_flash = None;
        self.sync_history.leave();
        self.skill_load = None;
        self.place_popover = None;
        self.library_reveal = None;
        self.content_scroll.handle.set_offset(Default::default());
        self.content_scroll.forget_drag();
    }
}
