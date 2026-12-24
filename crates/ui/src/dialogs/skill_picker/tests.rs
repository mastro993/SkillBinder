//! The Add skill picker headless, on the development world's places in small ([`places`]).

use super::SkillPicker;
use crate::activity::Landing;
use crate::dialogs::DialogState;
use crate::snapshot_query::fixture::{Fixture, places, set};
use crate::state::Change;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::{AddSkills, AppSnapshot, WorkspaceId, WorkspaceTargets};

/// Kit's key for the dialog's panel.
const DIALOG: &str = "skill-picker-dialog";
const ATLAS: &str = "nav-workspace-atlas-web";

/// The picker opened from the header of the page the sidebar row keyed `nav` opens.
fn open(snapshot: AppSnapshot, nav: &str) -> World {
    let mut world = World::showing(snapshot);
    click(&mut world, nav);
    click(&mut world, "add-skill");
    assert!(world.shows(DIALOG));
    // Its entrance settles before assistive technology reads its rows.
    world.pass(0.5);
    world
}

fn click(world: &mut World, key: &str) {
    world.rt.click(key);
    world.frame();
}

fn picker(world: &World) -> &SkillPicker {
    match &world.rt.state.window.as_ref().map(|window| &window.dialog) {
        Some(DialogState::SkillPicker(picker)) => picker,
        _ => panic!("the picker is open"),
    }
}

/// The skills listed, in order.
fn listed(world: &World) -> Vec<String> {
    let rows = world.keys("picker-skill-").into_iter();
    rows.map(|key| key.replace("picker-skill-", "")).collect()
}

/// The skills under Selected, in order.
fn selected(world: &World) -> Vec<String> {
    let cards = world.keys("picker-selected-").into_iter();
    cards
        .map(|key| key.replace("picker-selected-", ""))
        .collect()
}

/// Why Add is inactive, if it is.
fn refuses(world: &World) -> Option<String> {
    let inactive = world.has_state("picker-add", "disabled");
    let why = world.help_of("picker-add");
    assert_eq!(inactive, why.is_some(), "Add says why it is inactive");
    why
}

#[test]
fn it_opens_on_the_whole_library_with_the_places_own_skills_ticked_and_inactive() {
    let mut world = open(places().build(), ATLAS);
    let named = world.rt.find_by_role("dialog", "Add skill to atlas-web");
    assert!(named.is_ok(), "it names its place");
    assert_eq!(
        world.help_of("picker-place").as_deref(),
        Some("~/code/atlas-web")
    );
    assert!(world.focus_within("picker-search"));
    let library = [
        "api-design",
        "commit-messages",
        "release-notes",
        "sql-review",
        "ui-copy-tone",
    ];
    assert_eq!(listed(&world), library);
    let update = world.help_of("picker-update-api-design");
    assert_eq!(update.as_deref(), Some("Update available"));
    let here = "picker-check-release-notes";
    assert!(world.has_state(here, "checked") && world.has_state(here, "disabled"));
    let help = world.help_of("picker-skill-release-notes");
    assert_eq!(help.as_deref(), Some("Already here"));
    click(&mut world, "picker-skill-release-notes");
    assert!(selected(&world).is_empty());
    assert!(world.shows_text("Nothing selected"));
    assert_eq!(refuses(&world).as_deref(), Some("Select skills"));
}

#[test]
fn adding_two_skills_is_one_blocking_change_whose_toast_names_them() {
    let mut world = open(places().build(), ATLAS);
    click(&mut world, "picker-skill-sql-review");
    click(&mut world, "picker-check-api-design");
    assert_eq!(selected(&world), ["sql-review", "api-design"], "pick order");
    assert!(world.has_state("picker-check-sql-review", "checked"));
    assert_eq!(refuses(&world), None);
    assert!(world.rt.find_by_role("button", "Add 2").is_ok());
    click(&mut world, "picker-deselect-sql-review");
    assert_eq!(selected(&world), ["api-design"]);
    click(&mut world, "picker-skill-commit-messages");
    click(&mut world, "picker-add");
    assert!(!world.shows(DIALOG));
    let state = &world.rt.state;
    let strip = state.window.as_ref().map(|window| window.strip.is_some());
    assert_eq!(strip, Some(true), "under the progress strip");
    let Some(Change::Running(adding)) = &state.gate.change else {
        panic!("it blocks");
    };
    assert_eq!(adding.title(), "Adding 2 skills");
    assert_eq!(adding.toast(&Landing::default()), "Added 2 skills");
}

#[test]
fn a_workspace_picks_the_agents_of_each_skill_and_your_agents_have_none_to_pick() {
    let mut world = open(places().build(), ATLAS);
    click(&mut world, "picker-skill-sql-review");
    let pill = |rest: &str| format!("picker-pill-sql-review-{rest}");
    let (all, claude, universal) = (pill("all"), pill(".claude/skills"), pill(".agents/skills"));
    let on = |world: &World| [&all, &claude, &universal].map(|key| world.has_state(key, "checked"));
    assert_eq!(on(&world), [true, true, false], "the agents used there");
    let help = world.help_of(&all);
    assert_eq!(help.as_deref(), Some("Includes agents added later"));
    let unused = world.help_of(&universal);
    let says = "Universal\nCodex\n.agents/skills · not used here yet";
    assert_eq!(unused.as_deref(), Some(says));
    click(&mut world, &claude);
    assert_eq!(on(&world), [false; 3]);
    let warning = world.text_of("picker-pick-sql-review");
    assert_eq!(warning.as_deref(), Some("Pick an agent"));
    let why = refuses(&world);
    assert_eq!(why.as_deref(), Some("Pick an agent for sql-review"));
    click(&mut world, &universal);
    assert_eq!(refuses(&world), None);
    let place = crate::place::Resolved::of(&world.rt.state.snapshot, &picker(&world).place);
    let change = place.and_then(|place| super::change(&picker(&world).selection, &place));
    let shared = WorkspaceTargets::Dirs(set(&[".agents/skills"]));
    let saves = AddSkills::Workspace {
        id: WorkspaceId("atlas-web".to_owned()),
        dirs: set(&[".agents/skills"]),
        skills: [(crate::snapshot_query::fixture::id("sql-review"), shared)].into(),
    };
    assert_eq!(change, Some(saves), "a folder not used yet joins");

    let mut world = open(places().build(), "nav-agent-cursor");
    let preset = world.help_of("picker-preset");
    assert_eq!(preset.as_deref(), Some("Saved to Default"));
    click(&mut world, "picker-skill-api-design");
    assert_eq!(selected(&world), ["api-design"]);
    assert!(world.keys("picker-pill-").is_empty());
    assert_eq!(refuses(&world), None);
}

#[test]
fn a_workspace_with_no_agent_to_pick_says_so() {
    let bare = Fixture::new()
        .workspace("atlas-web", &[])
        .skill("pdf", "", None);
    let mut world = open(bare.build(), ATLAS);
    click(&mut world, "picker-skill-pdf");
    let says = world.text_of("picker-no-agents");
    assert_eq!(says.as_deref(), Some("You have no agents."));
    assert!(world.keys("picker-pill-").is_empty());
    assert!(refuses(&world).is_some());
}

#[test]
fn the_search_and_a_folder_narrow_the_library_and_clear_together() {
    let mut world = open(places().build(), ATLAS);
    let counts = |world: &World| {
        ["picker-folders-count-0", "picker-folders-count-1"].map(|key| world.text_of(key))
    };
    let shown = |all: &str, web: &str| [Some(all.to_owned()), Some(web.to_owned())];
    assert_eq!(counts(&world), shown("5", "2"));
    world.rt.paste("REVIEW");
    world.frame();
    assert_eq!(listed(&world), ["sql-review"], "by slug or description");
    assert_eq!(counts(&world), shown("1", "0"));
    click(&mut world, "picker-folders-1");
    assert!(listed(&world).is_empty());
    let title = world.text_of("picker-empty-title");
    assert_eq!(title.as_deref(), Some("No skills match"));
    click(&mut world, "picker-clear-search");
    assert_eq!(listed(&world).len(), 5, "the search and the folder");
}

#[test]
fn an_empty_library_says_so_with_nothing_to_clear() {
    let bare = Fixture::new().workspace("atlas-web", &[".claude/skills"]);
    let world = open(bare.build(), ATLAS);
    let title = world.text_of("picker-empty-title");
    assert_eq!(title.as_deref(), Some("No skills in your library"));
    assert!(!world.shows("picker-clear-search") && !world.shows("picker-folders"));
}

#[test]
fn cancel_the_close_button_and_escape_add_nothing_and_a_click_outside_keeps_it_open() {
    for leave in ["picker-cancel", "picker-close", "escape"] {
        let mut world = open(places().build(), ATLAS);
        click(&mut world, "picker-skill-sql-review");
        click(&mut world, "skill-picker-scrim");
        assert!(world.shows(DIALOG));
        match leave {
            "escape" => world.press(Key::Escape),
            key => click(&mut world, key),
        }
        world.pass(0.5);
        assert!(!world.shows(DIALOG), "{leave}");
        assert!(world.rt.state.gate.change.is_none());
        assert!(world.focus_within("add-skill"), "{leave}");
    }
}

#[test]
fn it_follows_the_library_and_closes_once_its_place_is_gone() {
    let mut world = open(places().build(), ATLAS);
    click(&mut world, "picker-skill-sql-review");
    click(&mut world, "picker-skill-api-design");
    let mut without = places().build();
    if let Some(library) = &mut without.library {
        let skills = &mut library.library.skills;
        skills.retain(|skill| skill.id.as_str() != "sql-review");
    }
    world.publish(without.clone());
    click(&mut world, "picker-add");
    let Some(Change::Running(adding)) = &world.rt.state.gate.change else {
        panic!("it adds the rest");
    };
    assert_eq!(adding.title(), "Adding api-design");

    let mut world = open(places().build(), ATLAS);
    without.workspaces.clear();
    world.publish(without);
    world.pass(0.5);
    assert!(!world.shows(DIALOG));
}

#[test]
fn many_folders_and_a_long_name_stay_inside_their_part_of_the_dialog() {
    let mut filed = places();
    for name in [
        "Research",
        "Databases",
        "Release",
        "Design",
        "Reviews",
        "Ops",
    ] {
        filed = filed.folder(&name.to_lowercase(), name);
    }
    let mut filed = filed.build();
    filed.workspaces[0].name = "a workspace whose name is long ".repeat(6);
    let world = open(filed, ATLAS);
    let shown = world.rt.elements();
    let rect = |key: &str| {
        let found = shown.iter().find(|e| e.key.as_deref() == Some(key));
        found.map_or_else(|| panic!("{key} shows"), |e| e.rect)
    };
    let right = |key: &str| rect(key)[0] + rect(key)[2];
    assert!(right("picker-folders") <= rect("picker-selected")[0]);
    assert!(right("picker-place") <= rect("picker-close")[0]);
    assert!(right("picker-close") <= right(DIALOG));
}
