use super::super::super::skill_list::ListProfile;
use super::super::super::skill_picker::Place;
use super::super::fixture::{agents, id, places};
use super::super::skill_list::tests::{agents_page, folder, list, placed, query, shown, workspace};
use super::super::{
    ActiveFilter, FilterCounts, LibraryFilter, ListCounts, ListModel, ListQuery, PlaceStatus,
};
use super::*;

/// The development world's places with `caveman` in the library, on for Claude Code, the
/// `caveman` plugin shipping it too, `fstack`, `zz-tools` shipping a `Caveman` of its own, and the Off `frontend-design`.
fn world() -> AppSnapshot {
    places()
        .skill("caveman", "Ultra-compressed replies.", None)
        .hold("caveman", "default", agents(&["claude-code"]))
        .plugin("caveman", &["caveman", "caveman-commit"], false)
        .plugin("fstack", &["feature-design", "tdd"], false)
        .plugin("frontend-design", &["frontend-design"], true)
        .plugin("zz-tools", &["Caveman"], false)
        .build()
}

const ALL: ListProfile<'static> = ListProfile::Library { folder: None };

fn filtered(active: ActiveFilter, updates: bool) -> ListQuery<'static> {
    ListQuery {
        library: LibraryFilter { active, updates },
        ..query("")
    }
}

fn library_counts(model: &ListModel<'_>) -> FilterCounts {
    match model.counts {
        ListCounts::Library(counts) => counts,
        ListCounts::Place(_) => unreachable!("Library counts its own"),
    }
}

#[test]
fn all_skills_lists_plugin_skills_among_library_skills_by_slug() {
    let snapshot = world();
    assert_eq!(
        shown(&list(&snapshot, &ALL, query(""))),
        [
            "library:api-design",
            "library:caveman",
            "caveman:caveman",
            "zz-tools:Caveman",
            "caveman:caveman-commit",
            "library:commit-messages",
            "fstack:feature-design",
            "frontend-design:frontend-design",
            "library:release-notes",
            "library:sql-review",
            "fstack:tdd",
            "library:ui-copy-tone",
        ],
        "a library skill comes before a plugin's of its slug, two plugins' by plugin name"
    );
}

#[test]
fn segments_and_counts_cover_plugin_skills_and_an_off_plugins_are_inactive() {
    let snapshot = world();
    let inactive = list(&snapshot, &ALL, filtered(ActiveFilter::Inactive, false));
    assert_eq!(
        shown(&inactive),
        ["frontend-design:frontend-design", "library:ui-copy-tone"]
    );
    let active = shown(&list(
        &snapshot,
        &ALL,
        filtered(ActiveFilter::Active, false),
    ));
    assert!(active.contains(&"fstack:tdd".to_owned()));
    assert!(!active.contains(&"frontend-design:frontend-design".to_owned()));
    assert_eq!(
        library_counts(&inactive),
        FilterCounts {
            all: 12,
            active: 10,
            inactive: 2,
            updates: 0,
        }
    );
    assert_eq!(library_total(&snapshot), Some(12));
}

#[test]
fn a_folder_tab_and_updates_list_no_plugin_skill() {
    let snapshot = world();
    let web = ListProfile::Library {
        folder: Some(folder(&snapshot, "Web")),
    };
    assert_eq!(
        shown(&list(&snapshot, &web, query(""))),
        ["library:release-notes", "library:ui-copy-tone"]
    );
    let updates = list(&snapshot, &ALL, filtered(ActiveFilter::All, true));
    assert_eq!(shown(&updates), ["library:api-design"]);
    assert_eq!(
        library_counts(&updates),
        FilterCounts {
            all: 1,
            active: 1,
            inactive: 0,
            updates: 1,
        }
    );
}

#[test]
fn search_finds_plugin_skills_by_slug_or_description() {
    let snapshot = world();
    assert_eq!(
        shown(&list(&snapshot, &ALL, query("feature"))),
        ["fstack:feature-design"]
    );
    assert_eq!(
        shown(&list(&snapshot, &ALL, query("of fstack"))),
        ["fstack:feature-design", "fstack:tdd"]
    );
}

#[test]
fn an_agents_page_lists_the_plugin_skills_it_loads_as_on_there() {
    let snapshot = world();
    let claude = agents_page(&snapshot, Place::Agent("claude-code".to_owned()));
    let model = list(&snapshot, &claude, query(""));
    assert_eq!(
        shown(&model),
        [
            "found:broken-frontmatter",
            "library:caveman",
            "caveman:caveman",
            "zz-tools:Caveman",
            "caveman:caveman-commit",
            "library:commit-messages",
            "fstack:feature-design",
            "library:release-notes",
            "library:sql-review",
            "fstack:tdd",
        ],
        "an Off plugin's skills are not listed"
    );
    let on = list(&snapshot, &claude, placed("", PlaceStatus::OnHere, false));
    assert_eq!(on.entries.len(), 9);
    let updates = list(&snapshot, &claude, placed("", PlaceStatus::All, true));
    assert_eq!(shown(&updates), Vec::<String>::new());
    assert_eq!(
        shown(&list(&snapshot, &claude, query("tdd"))),
        ["fstack:tdd"]
    );
}

#[test]
fn other_agents_universal_and_workspaces_list_no_plugin_skill() {
    let snapshot = world();
    let cursor = agents_page(&snapshot, Place::Agent("cursor".to_owned()));
    assert_eq!(
        shown(&list(&snapshot, &cursor, query(""))),
        ["library:sql-review"]
    );
    let universal = agents_page(&snapshot, Place::Universal);
    assert_eq!(
        shown(&list(&snapshot, &universal, query(""))),
        ["library:api-design"]
    );
    let atlas = workspace(&snapshot, "atlas-web");
    let listed = shown(&list(&snapshot, &atlas, query("")));
    assert!(listed.iter().all(|entry| entry.starts_with("library:")
        || entry.starts_with("found:")
        || entry.starts_with("ignored:")));
}

/// Each library skill a page marks "Also in", with the plugins it names.
fn marked<'a>(
    snapshot: &'a AppSnapshot,
    profile: &ListProfile<'_>,
) -> Vec<(&'a str, Vec<&'a str>)> {
    plugins_sharing(snapshot, page_plugin_skills(snapshot, profile))
        .into_iter()
        .map(|(id, plugins)| {
            let names = plugins.iter().map(|plugin| plugin.name.as_str()).collect();
            (id.as_str(), names)
        })
        .collect()
}

#[test]
fn a_page_marks_only_the_plugins_whose_skill_it_lists_too() {
    let snapshot = places()
        .skill("frontend-design", "", None)
        .plugin("frontend-design", &["frontend-design"], true)
        .plugin("fstack", &["sql-review"], false)
        .build();
    let both = vec![("sql-review", vec!["fstack"])];
    assert_eq!(
        marked(&snapshot, &ALL),
        [
            ("frontend-design", vec!["frontend-design"]),
            both[0].clone()
        ]
    );
    let claude = agents_page(&snapshot, Place::Agent("claude-code".to_owned()));
    assert_eq!(
        marked(&snapshot, &claude),
        both,
        "an Off plugin's skill is not listed"
    );
    let cursor = agents_page(&snapshot, Place::Agent("cursor".to_owned()));
    assert_eq!(marked(&snapshot, &cursor), [], "Cursor has no plugin");
    assert_eq!(
        marked(&snapshot, &agents_page(&snapshot, Place::Universal)),
        []
    );
    assert_eq!(marked(&snapshot, &workspace(&snapshot, "atlas-web")), []);
}

#[test]
fn a_library_skill_shares_its_slug_with_plugins_by_name_ignoring_case() {
    let snapshot = world();
    let sharing = plugins_sharing(&snapshot, page_plugin_skills(&snapshot, &ALL));
    let names: Vec<(&str, Vec<&str>)> = sharing
        .iter()
        .map(|(id, plugins)| {
            let names = plugins.iter().map(|plugin| plugin.name.as_str()).collect();
            (id.as_str(), names)
        })
        .collect();
    assert_eq!(names, [("caveman", vec!["caveman", "zz-tools"])]);
    let skill = |name: &str| {
        let plugin = snapshot.plugins.plugins.iter().find(|p| p.name == name);
        &plugin
            .unwrap_or_else(|| unreachable!("no plugin {name}"))
            .skills[0]
    };
    assert_eq!(library_twin(&snapshot, skill("fstack")), None);
    assert_eq!(
        library_twin(&snapshot, skill("zz-tools")),
        Some(&id("caveman"))
    );
}

#[test]
fn without_plugins_library_is_unchanged() {
    let snapshot = places().build();
    assert!(plugins_sharing(&snapshot, page_plugin_skills(&snapshot, &ALL)).is_empty());
    assert_eq!(library_total(&snapshot), Some(5));
    assert!(agent_plugin_skills(&snapshot, "claude-code").is_empty());
}
