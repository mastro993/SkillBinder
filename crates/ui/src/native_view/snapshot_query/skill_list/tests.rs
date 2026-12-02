use super::super::super::skill_picker::{Place, Resolved};
use super::super::fixture::{places, preset_id};
use super::super::{ActiveFilter, LibraryFilter, Places};
use super::*;
use super::{PlaceFilter, PlaceStatus};
use skillbinder_proto::{AppSnapshot, Folder};

/// The profile of `place`'s page, an agent's or Universal's.
pub(in super::super) fn agents_page(snapshot: &AppSnapshot, place: Place) -> ListProfile<'_> {
    match Resolved::of(snapshot, &place) {
        Some(Resolved::Agents { row, ids }) => ListProfile::Agents { place, row, ids },
        _ => unreachable!("no page for {place:?}"),
    }
}

pub(in super::super) fn workspace<'a>(snapshot: &'a AppSnapshot, name: &str) -> ListProfile<'a> {
    let found = snapshot.workspaces.iter().find(|w| w.name == name);
    ListProfile::Workspace(found.unwrap_or_else(|| unreachable!("no workspace {name}")))
}

pub(in super::super) fn folder<'a>(snapshot: &'a AppSnapshot, name: &str) -> &'a Folder {
    let library = snapshot.library.as_ref();
    let folders = library.map_or(&[][..], |library| &library.library.folders);
    let found = folders.iter().find(|folder| folder.name == name);
    found.unwrap_or_else(|| unreachable!("no folder {name}"))
}

pub(in super::super) fn query(search: &str) -> ListQuery<'_> {
    ListQuery {
        search,
        library: LibraryFilter::default(),
        place: PlaceFilter::default(),
        keep: None,
    }
}

/// `search` with the place pages' filter set to `status`, Updates on when `updates`.
pub(in super::super) fn placed(search: &str, status: PlaceStatus, updates: bool) -> ListQuery<'_> {
    ListQuery {
        place: PlaceFilter { status, updates },
        ..query(search)
    }
}

/// The list `profile` shows through the Default preset.
pub(in super::super) fn list<'a>(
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

/// Each entry as `library:<slug>`, `<plugin>:<slug>`, `found:<key>`, or `ignored:<key>`, in
/// order.
pub(in super::super) fn shown(model: &ListModel<'_>) -> Vec<String> {
    model
        .entries
        .iter()
        .map(|entry| match entry {
            ListEntry::Library(skill) => format!("library:{}", skill.id),
            ListEntry::Plugin(entry) => format!("{}:{}", entry.plugin.name, entry.skill.slug),
            ListEntry::Found(row) if row.ignored => format!("ignored:{}", row.key),
            ListEntry::Found(row) => format!("found:{}", row.key),
        })
        .collect()
}

pub(in super::super) fn counts(model: &ListModel<'_>) -> PlaceCounts {
    match model.counts {
        ListCounts::Place(counts) => counts,
        ListCounts::Library(_) => unreachable!("a place page counts its own"),
    }
}

fn on_here(model: &ListModel<'_>) -> usize {
    counts(model).on_here
}

/// A place page's counts: All, On here, Not in library, Ignored, then Updates.
fn place_counts(
    all: usize,
    on: usize,
    not_in: usize,
    ignored: usize,
    updates: usize,
) -> PlaceCounts {
    PlaceCounts {
        all,
        on_here: on,
        not_in_library: not_in,
        ignored,
        updates,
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
        place: PlaceFilter::default(),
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
fn each_pages_filters_never_narrow_the_others() {
    let snapshot = places().build();
    let filtered = ListQuery {
        search: "",
        library: LibraryFilter {
            active: ActiveFilter::Inactive,
            updates: true,
        },
        place: PlaceFilter::default(),
        keep: None,
    };
    let model = list(&snapshot, &workspace(&snapshot, "atlas-web"), filtered);
    assert_eq!(shown(&model).len(), 3);
    let placed = placed("", PlaceStatus::Ignored, true);
    let model = list(&snapshot, &ListProfile::Library { folder: None }, placed);
    assert_eq!(
        shown(&model).len(),
        5,
        "and the place pages' never narrows Library"
    );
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
        place: PlaceFilter::default(),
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

#[test]
fn a_place_pages_segments_count_each_kind_of_entry() {
    let snapshot = places().build();
    let claude = agents_page(&snapshot, Place::Agent("claude-code".to_owned()));
    let universal = agents_page(&snapshot, Place::Universal);
    let cases = [
        (
            workspace(&snapshot, "atlas-web"),
            place_counts(3, 1, 1, 1, 0),
        ),
        (
            workspace(&snapshot, "orbit-api"),
            place_counts(1, 0, 1, 0, 0),
        ),
        (claude, place_counts(4, 3, 1, 0, 0)),
        (universal, place_counts(1, 1, 0, 0, 1)),
    ];
    for (at, (profile, expected)) in cases.into_iter().enumerate() {
        assert_eq!(
            counts(&list(&snapshot, &profile, query(""))),
            expected,
            "case {at}"
        );
    }
}

#[test]
fn each_segment_keeps_its_kind_of_entry() {
    let snapshot = places().build();
    let atlas = workspace(&snapshot, "atlas-web");
    let cases = [
        (
            PlaceStatus::All,
            vec![
                "found:component-patterns",
                "ignored:legacy-lint",
                "library:release-notes",
            ],
        ),
        (PlaceStatus::OnHere, vec!["library:release-notes"]),
        (PlaceStatus::NotInLibrary, vec!["found:component-patterns"]),
        (PlaceStatus::Ignored, vec!["ignored:legacy-lint"]),
    ];
    for (status, expected) in cases {
        let model = list(&snapshot, &atlas, placed("", status, false));
        assert_eq!(shown(&model), expected, "{status:?}");
    }
}

#[test]
fn updates_combines_with_a_segment_and_the_search_and_the_counts_apply_the_other_filter() {
    let snapshot = places().build();
    let universal = agents_page(&snapshot, Place::Universal);
    let model = list(&snapshot, &universal, placed("", PlaceStatus::OnHere, true));
    assert_eq!(shown(&model), ["library:api-design"]);
    assert_eq!(counts(&model), place_counts(1, 1, 0, 0, 1));
    let model = list(
        &snapshot,
        &universal,
        placed("http", PlaceStatus::Ignored, false),
    );
    assert_eq!(shown(&model), Vec::<String>::new());
    assert_eq!(
        counts(&model),
        place_counts(1, 1, 0, 0, 0),
        "Updates counts what the segment keeps"
    );
    let atlas = workspace(&snapshot, "atlas-web");
    let model = list(&snapshot, &atlas, placed("react", PlaceStatus::All, false));
    assert_eq!(
        counts(&model),
        place_counts(1, 0, 1, 0, 0),
        "the counts follow the search"
    );
    let model = list(
        &snapshot,
        &atlas,
        placed("", PlaceStatus::NotInLibrary, true),
    );
    assert_eq!(
        model.blank(),
        Some(Blank::NoMatch),
        "a found skill has no update"
    );
}

#[test]
fn a_place_page_with_nothing_to_list_keeps_its_empty_state_under_a_carried_filter() {
    let snapshot = places().build();
    let docs = workspace(&snapshot, "docs-site");
    let orbit = workspace(&snapshot, "orbit-api");
    let carried = placed("", PlaceStatus::NotInLibrary, true);
    assert_eq!(
        list(&snapshot, &docs, carried).blank(),
        Some(Blank::Nothing)
    );
    let on_here = list(&snapshot, &orbit, placed("", PlaceStatus::OnHere, false));
    assert_eq!(on_here.blank(), Some(Blank::NoMatch));
    let not_in = list(
        &snapshot,
        &orbit,
        placed("", PlaceStatus::NotInLibrary, false),
    );
    assert!(
        !not_in.nothing_on(),
        "the nothing-on line shows only under All"
    );
}
