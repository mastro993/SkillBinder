use super::super::super::skill_picker::{Place, Resolved};
use super::super::fixture::{places, preset_id};
use super::super::{ActiveFilter, LibraryFilter, Places};
use super::*;
use skillbinder_proto::{AppSnapshot, Folder};

/// The profile of `place`'s page, an agent's or Universal's.
fn agents_page(snapshot: &AppSnapshot, place: Place) -> ListProfile<'_> {
    match Resolved::of(snapshot, &place) {
        Some(Resolved::Agents { row, ids }) => ListProfile::Agents { place, row, ids },
        _ => unreachable!("no page for {place:?}"),
    }
}

fn workspace<'a>(snapshot: &'a AppSnapshot, name: &str) -> ListProfile<'a> {
    let found = snapshot.workspaces.iter().find(|w| w.name == name);
    ListProfile::Workspace(found.unwrap_or_else(|| unreachable!("no workspace {name}")))
}

fn folder<'a>(snapshot: &'a AppSnapshot, name: &str) -> &'a Folder {
    let library = snapshot.library.as_ref();
    let folders = library.map_or(&[][..], |library| &library.library.folders);
    let found = folders.iter().find(|folder| folder.name == name);
    found.unwrap_or_else(|| unreachable!("no folder {name}"))
}

fn query(search: &str) -> ListQuery<'_> {
    ListQuery {
        search,
        library: LibraryFilter::default(),
        keep: None,
    }
}

/// The list `profile` shows through the Default preset.
fn list<'a>(
    snapshot: &'a AppSnapshot,
    profile: &ListProfile<'_>,
    query: ListQuery<'_>,
) -> ListModel<'a> {
    let places = Places::new(snapshot);
    skill_list(
        snapshot,
        &places,
        profile,
        Some(&preset_id("default")),
        query,
    )
}

/// Each entry as `library:<slug>`, `found:<key>`, or `ignored:<key>`, in order.
fn shown(model: &ListModel<'_>) -> Vec<String> {
    model
        .entries
        .iter()
        .map(|entry| match entry {
            ListEntry::Library(skill) => format!("library:{}", skill.id),
            ListEntry::Found(row) if row.ignored => format!("ignored:{}", row.key),
            ListEntry::Found(row) => format!("found:{}", row.key),
        })
        .collect()
}

fn on_here(model: &ListModel<'_>) -> usize {
    match model.counts {
        ListCounts::Place(counts) => counts.on_here,
        ListCounts::Library(_) => unreachable!("a place page counts its own"),
    }
}

#[test]
fn library_lists_its_folders_skills_by_slug_and_no_found_skill() {
    let snapshot = places().build();
    let all = list(&snapshot, &ListProfile::Library { folder: None }, query(""));
    assert_eq!(
        shown(&all),
        [
            "library:api-design",
            "library:commit-messages",
            "library:release-notes",
            "library:sql-review",
            "library:ui-copy-tone",
        ]
    );
    let web = ListProfile::Library {
        folder: Some(folder(&snapshot, "Web")),
    };
    assert_eq!(
        shown(&list(&snapshot, &web, query(""))),
        ["library:release-notes", "library:ui-copy-tone"]
    );
}

#[test]
fn librarys_filters_and_search_narrow_it_and_its_counts_follow_the_search() {
    let snapshot = places().build();
    let inactive = ListQuery {
        search: "re",
        library: LibraryFilter {
            active: ActiveFilter::Inactive,
            updates: false,
        },
        keep: None,
    };
    let model = list(&snapshot, &ListProfile::Library { folder: None }, inactive);
    assert_eq!(shown(&model), ["library:ui-copy-tone"]);
    assert_eq!(
        model.counts,
        ListCounts::Library(FilterCounts {
            all: 3,
            active: 2,
            inactive: 1,
            updates: 0,
        }),
        "release-notes, sql-review, and ui-copy-tone match 're'"
    );
    let keep = id_of(&snapshot, "release-notes");
    let kept = ListQuery {
        keep: Some(keep),
        ..inactive
    };
    let model = list(&snapshot, &ListProfile::Library { folder: None }, kept);
    assert_eq!(
        shown(&model),
        ["library:release-notes", "library:ui-copy-tone"],
        "the open popover's skill stays listed"
    );
}

fn id_of<'a>(snapshot: &'a AppSnapshot, slug: &str) -> &'a SkillId {
    let skills = snapshot.library.iter().flat_map(|l| &l.library.skills);
    let found = skills.map(|skill| &skill.id).find(|id| id.as_str() == slug);
    found.unwrap_or_else(|| unreachable!("no skill {slug}"))
}

#[test]
fn a_workspace_lists_its_skills_and_its_found_and_ignored_ones_by_slug() {
    let snapshot = places().build();
    let model = list(&snapshot, &workspace(&snapshot, "atlas-web"), query(""));
    assert_eq!(
        shown(&model),
        [
            "found:component-patterns",
            "ignored:legacy-lint",
            "library:release-notes",
        ]
    );
    assert_eq!(on_here(&model), 1);
}

#[test]
fn an_agent_lists_the_presets_skills_for_its_directory_and_its_found_ones() {
    let snapshot = places().build();
    let claude = agents_page(&snapshot, Place::Agent("claude-code".to_owned()));
    let model = list(&snapshot, &claude, query(""));
    assert_eq!(
        shown(&model),
        [
            "found:broken-frontmatter",
            "library:commit-messages",
            "library:release-notes",
            "library:sql-review",
        ]
    );
    assert_eq!(on_here(&model), 3);
    let universal = agents_page(&snapshot, Place::Universal);
    assert_eq!(
        shown(&list(&snapshot, &universal, query(""))),
        ["library:api-design"]
    );
}

#[test]
fn an_agent_page_without_an_active_preset_lists_only_its_found_skills() {
    let snapshot = places().build();
    let claude = agents_page(&snapshot, Place::Agent("claude-code".to_owned()));
    let places = Places::new(&snapshot);
    let model = skill_list(&snapshot, &places, &claude, None, query(""));
    assert_eq!(shown(&model), ["found:broken-frontmatter"]);
    assert_eq!(on_here(&model), 0);
}

#[test]
fn search_narrows_a_place_pages_skills_and_found_ones_and_its_count() {
    let snapshot = places().build();
    let atlas = workspace(&snapshot, "atlas-web");
    let cases = [
        ("react", vec!["found:component-patterns"], 0),
        ("lint", vec!["ignored:legacy-lint"], 0),
        ("notes", vec!["library:release-notes"], 1),
    ];
    for (search, expected, count) in cases {
        let model = list(&snapshot, &atlas, query(search));
        assert_eq!(shown(&model), expected, "searching {search:?}");
        assert_eq!(on_here(&model), count, "searching {search:?}");
    }
}

#[test]
fn librarys_filters_never_narrow_a_place_page() {
    let snapshot = places().build();
    let filtered = ListQuery {
        search: "",
        library: LibraryFilter {
            active: ActiveFilter::Inactive,
            updates: true,
        },
        keep: None,
    };
    let model = list(&snapshot, &workspace(&snapshot, "atlas-web"), filtered);
    assert_eq!(shown(&model).len(), 3);
}

#[test]
fn an_empty_list_is_no_match_when_narrowed_and_nothing_otherwise() {
    let snapshot = places().build();
    let library = ListProfile::Library { folder: None };
    let docs = workspace(&snapshot, "docs-site");
    let active = ListQuery {
        search: "ui-copy",
        library: LibraryFilter {
            active: ActiveFilter::Active,
            updates: false,
        },
        keep: None,
    };
    let cases = [
        (&library, query(""), None),
        (&library, query("zzz"), Some(Blank::NoMatch)),
        (&library, active, Some(Blank::NoMatch)),
        (&docs, query(""), Some(Blank::Nothing)),
        (&docs, query("zzz"), Some(Blank::NoMatch)),
    ];
    for (at, (profile, query, expected)) in cases.into_iter().enumerate() {
        assert_eq!(
            list(&snapshot, profile, query).blank(),
            expected,
            "case {at}"
        );
    }
}

#[test]
fn a_place_page_says_nothing_is_on_only_without_a_search() {
    let snapshot = places().build();
    let orbit = workspace(&snapshot, "orbit-api");
    let atlas = workspace(&snapshot, "atlas-web");
    let library = ListProfile::Library { folder: None };
    let cases = [
        (&orbit, "", true),
        (&orbit, "db", false),
        (&atlas, "", false),
        (&atlas, "react", false),
        (&library, "", false),
    ];
    for (profile, search, expected) in cases {
        let model = list(&snapshot, profile, query(search));
        assert_eq!(model.nothing_on(), expected, "searching {search:?}");
    }
}
