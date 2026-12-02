//! The header breadcrumb: the current page's title under its sidebar section.

use super::library::LibraryTab;
use super::{NativeView, Route};
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_kit::{Context, IntoElement, Styled};
use skillbinder_proto::{Plugin, PluginId};

/// One breadcrumb step; `target` is the route it opens, with the Library tab it shows when it
/// chooses one, and the last step opens nothing.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Crumb {
    pub label: String,
    pub target: Option<(Route, Option<LibraryTab>)>,
}

impl Crumb {
    fn text(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            target: None,
        }
    }

    fn link(label: impl Into<String>, route: Route, tab: Option<LibraryTab>) -> Self {
        Self {
            label: label.into(),
            target: Some((route, tab)),
        }
    }
}

/// The steps leading to `route`, ending in its title. A section without a page of its own is
/// plain text. A plugin's pages sit under Library › Plugins, which open All skills and the
/// Plugins tab.
pub(super) fn crumbs<'a>(
    route: &Route,
    plugin: impl Fn(&PluginId) -> Option<&'a Plugin>,
) -> Vec<Crumb> {
    let plugin_name = |id: &PluginId| plugin(id).map_or_else(|| id.to_string(), |p| p.name.clone());
    let plugins = || {
        [
            Crumb::link("Library", Route::Library, Some(LibraryTab::All)),
            Crumb::link("Plugins", Route::Library, Some(LibraryTab::Plugins)),
        ]
    };
    match route {
        Route::Skill(id) => vec![
            Crumb::link("Library", Route::Library, None),
            Crumb::text(id.to_string()),
        ],
        Route::Plugin(id) => plugins()
            .into_iter()
            .chain([Crumb::text(plugin_name(id))])
            .collect(),
        Route::PluginSkill(id, slug) => plugins()
            .into_iter()
            .chain([
                Crumb::link(plugin_name(id), Route::Plugin(id.clone()), None),
                Crumb::text(slug.clone()),
            ])
            .collect(),
        Route::Explore => vec![Crumb::text("Explore")],
        Route::Sync => vec![Crumb::text("Sync")],
        Route::Settings => vec![Crumb::text("Settings")],
        // Library and the place pages draw their own title instead.
        Route::Library | Route::Workspace(_) | Route::Agent(_) | Route::Universal => {
            vec![Crumb::text(String::new())]
        }
    }
}

impl NativeView {
    pub(super) fn render_breadcrumb(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.entity().downgrade();
        let steps = crumbs(&self.route, |id| self.plugin(id));
        Breadcrumb::new()
            .min_w_0()
            .children(steps.into_iter().map(|crumb| {
                let item = BreadcrumbItem::new(crumb.label);
                let Some((route, tab)) = crumb.target else {
                    return item;
                };
                let weak = weak.clone();
                item.on_click(move |_, window, cx| {
                    let _ = weak.update(cx, |view, cx| {
                        if let Some(tab) = &tab {
                            view.library_tab = tab.clone();
                        }
                        view.navigate(route.clone(), window, cx);
                    });
                })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::snapshot_query::fixture::Fixture;
    use super::*;
    use skillbinder_proto::{SkillId, WorkspaceId};

    fn labels(route: Route) -> Vec<String> {
        let snapshot = Fixture::new().build();
        crumbs(&route, |id| snapshot.plugins.plugin(id))
            .into_iter()
            .map(|crumb| crumb.label)
            .collect()
    }

    #[test]
    fn pages_without_a_section_are_their_title_alone() {
        for (route, title) in [
            (Route::Library, ""),
            (Route::Workspace(WorkspaceId::new()), ""),
            (Route::Agent("codex".to_owned()), ""),
            (Route::Universal, ""),
            (Route::Sync, "Sync"),
            (Route::Settings, "Settings"),
        ] {
            assert_eq!(labels(route), [title]);
        }
    }

    #[test]
    fn a_skill_page_follows_library_and_links_back() {
        let skill = crumbs(&Route::Skill(SkillId("pdf".into())), |_| None);
        assert_eq!(skill[0].target, Some((Route::Library, None)));
        assert_eq!(skill[1].label, "pdf");
    }

    #[test]
    fn plugin_pages_sit_under_library_and_plugins() {
        let id = PluginId("fstack@fedemas".to_owned());
        let route = Route::PluginSkill(id.clone(), "feature-design".to_owned());
        let snapshot = Fixture::new().build();
        let steps = crumbs(&route, |id| snapshot.plugins.plugin(id));
        let labels: Vec<&str> = steps.iter().map(|crumb| crumb.label.as_str()).collect();
        // A plugin no read lists names itself by its id.
        assert_eq!(
            labels,
            ["Library", "Plugins", "fstack@fedemas", "feature-design"]
        );
        assert_eq!(
            steps[0].target,
            Some((Route::Library, Some(LibraryTab::All)))
        );
        assert_eq!(
            steps[1].target,
            Some((Route::Library, Some(LibraryTab::Plugins)))
        );
        assert_eq!(steps[2].target, Some((Route::Plugin(id), None)));
        assert_eq!(steps[3].target, None);
    }
}
