use crate::state::Route;
use crate::testing::World;
use rune::Key;
use skillbinder_proto::OrganizationChange;
use skillbinder_proto::command_line::{Change, Consent, Request};

/// Kit's key for the dialog's panel.
const DIALOG: &str = "delete-folder-dialog";

fn with_folder(name: &str) -> (World, String) {
    let mut world = World::live();
    let client = world.rt.state.svc.client.clone();
    let change = OrganizationChange::CreateFolder { name: name.into() };
    let created = world.block_on(client.change_organization(change));
    let Ok(library) = created else {
        panic!("the folder is created: {created:?}");
    };
    let folders = library.library.folders;
    let Some(folder) = folders.into_iter().find(|folder| folder.name == name) else {
        panic!("the library has {name}");
    };
    let tab = crate::pages::library::tab_key(Some(&folder.id));
    let shown = tab.clone();
    world.until("the folder's tab shows", move |rt| {
        rt.find(&shown).is_some()
    });
    (world, tab)
}

fn ask(world: &mut World, tab: &str) {
    let Some((x, y)) = world.rt.find(tab) else {
        panic!("{tab} shows");
    };
    world.rt.secondary_down(x, y);
    world.rt.secondary_up(x, y);
    world.frame();
    world.rt.click("folder-delete");
    world.frame();
    assert!(world.shows(DIALOG));
    assert!(world.focus_within(DIALOG), "the dialog takes focus");
}

fn deleting(world: &World) -> bool {
    world.rt.state.gate.attempt.is_some()
}

#[test]
fn return_confirms_nothing_and_escape_gives_focus_back_to_the_tab() {
    let (mut world, tab) = with_folder("Docs");
    ask(&mut world, &tab);
    world.press(Key::Enter);
    assert!(world.shows(DIALOG), "Return closes nothing");
    assert!(!deleting(&world), "Return starts nothing");
    world.press(Key::Escape);
    assert!(!world.shows(DIALOG));
    assert_eq!(world.rt.presented_focus_key(), Some(tab.as_str()));
}

#[test]
fn the_dialog_holds_while_its_delete_runs_and_closes_when_it_lands() {
    let (mut world, tab) = with_folder("Docs");
    ask(&mut world, &tab);
    world.rt.click("folder-delete-confirm");
    world.frame();
    assert!(deleting(&world));
    assert!(world.disabled("folder-delete-cancel"));
    world.press(Key::Escape);
    world.rt.pointer_down(4.0, 4.0);
    world.rt.pointer_up(4.0, 4.0);
    world.frame();
    assert!(world.shows(DIALOG), "nothing dismisses it while it runs");
    world.until("the delete lands", |rt| rt.state.gate.attempt.is_none());
    assert!(!world.shows(DIALOG));
    world.until("the tab is gone", move |rt| rt.find(&tab).is_none());
    assert_eq!(world.rt.presented_focus_key(), Some("folder-all"));
}

#[test]
fn a_command_s_change_refuses_the_window_s_and_shows_once_it_lands() {
    let (mut world, tab) = with_folder("Docs");
    ask(&mut world, &tab);
    let connection = world.commands.connect();
    let change = Change::CreateFolder {
        name: "Specs".into(),
    };
    let consent = Consent::default();
    let _session = connection.run(Request::Change { change, consent });
    world.until("the command holds the gate", |rt| {
        rt.state.gate.commands > 0
    });
    assert!(world.disabled("folder-delete-confirm"));
    super::confirm(&mut world.rt.state);
    assert!(!deleting(&world), "the window refuses a change");
    world.until("the command's folder shows", |rt| {
        let tabs = rt
            .elements()
            .into_iter()
            .filter(|element| element.role == "tab");
        tabs.into_iter()
            .any(|tab| tab.accessible_name.as_deref() == Some("Specs"))
    });
    world.until("the gate opens", |rt| rt.state.gate.commands == 0);
    world.frame();
    assert!(!world.disabled("folder-delete-confirm"));
}

#[test]
fn leaving_the_page_while_the_delete_runs_waits_for_its_landing() {
    let (mut world, tab) = with_folder("Docs");
    ask(&mut world, &tab);
    world.rt.click("folder-delete-confirm");
    world.frame();
    world.rt.state.navigate(|nav| nav.go(Route::Sync));
    world.frame();
    assert!(world.shows(DIALOG), "the page holds while the delete runs");
    world.until("the delete lands", |rt| rt.state.gate.attempt.is_none());
    assert!(!world.shows(DIALOG));
}

#[test]
fn hiding_the_window_while_the_delete_runs_keeps_the_gate_closed_until_it_lands() {
    let (mut world, tab) = with_folder("Docs");
    ask(&mut world, &tab);
    let _connection = world.commands.connect();
    world.frame();
    world.rt.click("folder-delete-confirm");
    world.frame();
    assert_eq!(world.rt.request_close(), rune::CloseResponse::Defer);
    assert!(world.rt.state.window.is_none());
    let blocked =
        |rt: &rune::Runtime<crate::state::State>| rt.state.gate.blocked(&rt.state.snapshot);
    assert!(
        blocked(&world.rt),
        "the delete still runs, so a change waits"
    );
    world.until("the delete lands", |rt| !blocked(rt));
}
