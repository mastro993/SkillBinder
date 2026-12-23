use super::super::fixture::{agent, agents, places, preset_id, universal, workspace};
use super::*;

fn on(status: PlaceStatus) -> PlaceFilter {
    PlaceFilter {
        status,
        updates: false,
    }
}

const ALL: PlaceFilter = PlaceFilter {
    status: PlaceStatus::All,
    updates: false,
};
const UPDATES: PlaceFilter = PlaceFilter {
    status: PlaceStatus::All,
    updates: true,
};

/// The list `place` shows through the Default preset.
fn list<'a>(
    snapshot: &'a AppSnapshot,
    place: &Resolved<'a>,
    search: &str,
    filter: PlaceFilter,
) -> PlaceList<'a> {
    let active = preset_id("default");
    place_list(snapshot, place, Some(&active), search, filter)
}

/// Each entry as `library:<slug>`, `<plugin>:<slug>`, `found:<key>`, or `ignored:<key>`, in
/// order.
fn shown(list: &PlaceList<'_>) -> Vec<String> {
    let entries = list.entries.iter();
    let named = entries.map(|entry| match entry {
        PlaceEntry::Library(skill) => format!("library:{}", skill.id),
        PlaceEntry::Plugin(entry) => format!("{}:{}", entry.plugin.name, entry.skill.slug),
        PlaceEntry::Found(row) if row.ignored => format!("ignored:{}", row.key),
        PlaceEntry::Found(row) => format!("found:{}", row.key),
    });
    named.collect()
}

/// A list's counts: All, On here, Not in library, Ignored, then Updates.
fn counts(list: &PlaceList<'_>) -> [usize; 5] {
    let PlaceCounts {
        all,
        on_here,
        not_in_library,
        ignored,
        updates,
    } = list.counts;
    [all, on_here, not_in_library, ignored, updates]
}

#[test]
fn a_place_lists_the_skills_it_holds_and_the_ones_found_there_by_slug_and_counts_each_kind() {
    let snapshot = places().build();
    let atlas = [
        "found:component-patterns",
        "ignored:legacy-lint",
        "library:release-notes",
    ];
    let claude = [
        "found:broken-frontmatter",
        "library:commit-messages",
        "library:release-notes",
        "library:sql-review",
    ];
    let cases = [
        (
            workspace(&snapshot, "atlas-web"),
            &atlas[..],
            [3, 1, 1, 1, 0],
        ),
        (
            workspace(&snapshot, "orbit-api"),
            &["found:db-migrations"],
            [1, 0, 1, 0, 0],
        ),
        (
            agent(&snapshot, "claude-code"),
            &claude[..],
            [4, 3, 1, 0, 0],
        ),
        (
            universal(&snapshot),
            &["library:api-design"],
            [1, 1, 0, 0, 1],
        ),
    ];
    for (place, expected, counted) in cases {
        let model = list(&snapshot, &place, "", ALL);
        assert_eq!(shown(&model), expected, "{}", place.name());
        assert_eq!(counts(&model), counted, "{}", place.name());
    }
}

#[test]
fn an_agents_page_without_an_active_preset_lists_only_its_found_skills() {
    let snapshot = places().build();
    let claude = agent(&snapshot, "claude-code");
    let model = place_list(&snapshot, &claude, None, "", ALL);
    assert_eq!(shown(&model), ["found:broken-frontmatter"]);
    assert_eq!(model.counts.on_here, 0);
}

#[test]
fn an_agent_linked_to_the_universal_directory_lists_its_skills() {
    let snapshot = places()
        .agent("zed", "Zed", ".zed/skills", ".zed/skills", true)
        .linked(".agents/skills")
        .build();
    let model = list(&snapshot, &agent(&snapshot, "zed"), "", ALL);
    assert_eq!(shown(&model), ["library:api-design"]);
}

#[test]
fn the_search_and_each_filter_narrow_the_list_and_the_counts_apply_the_other_filter() {
    let snapshot = places().build();
    let atlas = workspace(&snapshot, "atlas-web");
    let universal = universal(&snapshot);
    let on_here = on(PlaceStatus::OnHere);
    let on_with_updates = PlaceFilter {
        updates: true,
        ..on_here
    };
    let (none, found) = (&[][..], &["found:component-patterns"][..]);
    let (notes, api) = (&["library:release-notes"][..], &["library:api-design"][..]);
    let ignored = &["ignored:legacy-lint"][..];
    let cases = [
        (&atlas, "react", ALL, found, [1, 0, 1, 0, 0]),
        (&atlas, "lint", ALL, ignored, [1, 0, 0, 1, 0]),
        (&atlas, "notes", ALL, notes, [1, 1, 0, 0, 0]),
        (&atlas, "", on_here, notes, [3, 1, 1, 1, 0]),
        (
            &atlas,
            "",
            on(PlaceStatus::NotInLibrary),
            found,
            [3, 1, 1, 1, 0],
        ),
        (
            &atlas,
            "",
            on(PlaceStatus::Ignored),
            ignored,
            [3, 1, 1, 1, 0],
        ),
        (&atlas, "", UPDATES, none, [0, 0, 0, 0, 0]),
        (&universal, "", on_with_updates, api, [1, 1, 0, 0, 1]),
        (
            &universal,
            "http",
            on(PlaceStatus::Ignored),
            none,
            [1, 1, 0, 0, 0],
        ),
    ];
    for (place, search, filter, expected, counted) in cases {
        let model = list(&snapshot, place, search, filter);
        let case = format!("{} {search:?} {filter:?}", place.name());
        assert_eq!(shown(&model), expected, "{case}");
        assert_eq!(counts(&model), counted, "{case}");
    }
}

#[test]
fn an_empty_list_is_no_match_when_narrowed_and_nothing_otherwise() {
    let snapshot = places().build();
    let docs = workspace(&snapshot, "docs-site");
    let orbit = workspace(&snapshot, "orbit-api");
    let carried = PlaceFilter {
        status: PlaceStatus::NotInLibrary,
        updates: true,
    };
    let cases = [
        (&orbit, "", ALL, None),
        (&docs, "", ALL, Some(Blank::Nothing)),
        (&docs, "zzz", ALL, Some(Blank::NoMatch)),
        // A page with nothing to list keeps its own empty state under a carried filter.
        (&docs, "", carried, Some(Blank::Nothing)),
        (&orbit, "", on(PlaceStatus::OnHere), Some(Blank::NoMatch)),
    ];
    for (place, search, filter, expected) in cases {
        let blank = list(&snapshot, place, search, filter).blank();
        assert_eq!(blank, expected, "{} {search:?} {filter:?}", place.name());
    }
}

#[test]
fn a_list_says_nothing_is_on_only_while_nothing_narrows_it() {
    let snapshot = places().build();
    let orbit = workspace(&snapshot, "orbit-api");
    let atlas = workspace(&snapshot, "atlas-web");
    let cases = [
        (&orbit, "", ALL, true),
        (&orbit, "db", ALL, false),
        (&orbit, "", on(PlaceStatus::NotInLibrary), false),
        (&atlas, "", ALL, false),
        (&atlas, "react", ALL, false),
    ];
    for (place, search, filter, expected) in cases {
        let model = list(&snapshot, place, search, filter);
        let case = format!("{} {search:?} {filter:?}", place.name());
        assert_eq!(model.nothing_on(), expected, "{case}");
    }
}

#[test]
fn only_an_agents_page_lists_the_plugin_skills_on_there() {
    let snapshot = places()
        .skill("caveman", "Ultra-compressed replies.", None)
        .hold("caveman", "default", agents(&["claude-code"]))
        .plugin("caveman", &["caveman", "caveman-commit"], false)
        .plugin("fstack", &["tdd"], false)
        .plugin("frontend-design", &["frontend-design"], true)
        .plugin("zz-tools", &["Caveman"], false)
        .build();
    let claude = agent(&snapshot, "claude-code");
    let model = list(&snapshot, &claude, "", on(PlaceStatus::OnHere));
    assert_eq!(
        shown(&model),
        [
            "library:caveman",
            "caveman:caveman",
            "zz-tools:Caveman",
            "caveman:caveman-commit",
            "library:commit-messages",
            "library:release-notes",
            "library:sql-review",
            "fstack:tdd",
        ],
        "a library skill first, then two plugins' by name, and no Off plugin's"
    );
    let updates = list(&snapshot, &claude, "", UPDATES);
    assert_eq!(updates.blank(), Some(Blank::NoMatch));
    let tdd = list(&snapshot, &claude, "of fstack", ALL);
    assert_eq!(shown(&tdd), ["fstack:tdd"], "by its description");
    let others = [
        agent(&snapshot, "cursor"),
        universal(&snapshot),
        workspace(&snapshot, "atlas-web"),
    ];
    for place in others {
        let model = list(&snapshot, &place, "", ALL);
        let plugin = |entry: &PlaceEntry<'_>| matches!(entry, PlaceEntry::Plugin(_));
        assert!(!model.entries.iter().any(plugin), "{}", place.name());
    }
}
