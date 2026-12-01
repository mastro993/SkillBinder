//! Add skill's split button in a GPUI test window, drawn by a stand-in for the native view that
//! records what its halves and its menu's rows ask for.

use super::super::controls::frames::{Drawn, node, readings};
use super::super::skill_picker::Place;
use super::{Adder, Inert, add_split};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AccessibilityFrame, Context, IntoElement, Render, TestAppContext, Window};
use skillbinder_proto::WorkspaceId;
use std::collections::BTreeSet;

/// Stands in for the native view on a workspace's page whose found skills not ignored are
/// `offered`, recording each call instead of making it.
struct Host {
    offered: Vec<(String, String)>,
    inert: Option<Inert>,
    calls: Vec<String>,
}

impl Host {
    fn new(offered: &[(&str, &str)], inert: Option<Inert>) -> Self {
        Self {
            offered: offered
                .iter()
                .map(|(slug, key)| ((*slug).to_owned(), (*key).to_owned()))
                .collect(),
            inert,
            calls: Vec::new(),
        }
    }
}

impl Adder for Host {
    fn pick(&mut self, place: Place, _: &mut Window, _: &mut Context<Self>) {
        self.calls.push(format!("pick {place:?}"));
    }

    fn import_only(&mut self, keys: BTreeSet<String>, _: &mut Window, _: &mut Context<Self>) {
        self.calls.push(format!("import {keys:?}"));
    }

    fn ignore(&mut self, rows: Vec<(String, String)>, _: &mut Context<Self>) {
        self.calls.push(format!("ignore {rows:?}"));
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        add_split(web(), self.offered.clone(), self.inert, cx)
    }
}

fn web() -> Place {
    Place::Workspace(WorkspaceId("web".to_owned()))
}

/// The role's name and whether it is disabled, of the node the bridge reports under `id`.
fn state(frame: &AccessibilityFrame, id: &str) -> (Option<String>, bool) {
    let node = node(frame, id).unwrap_or_else(|| panic!("the bridge has no {id}"));
    let node = frame
        .accessibility_node(node)
        .unwrap_or_else(|| panic!("{id} is not in the accessibility tree"));
    (node.label().map(str::to_owned), node.is_disabled())
}

fn calls(drawn: &Drawn<Host>, cx: &mut TestAppContext) -> Vec<String> {
    cx.read(|cx| drawn.view.read(cx).calls.clone())
}

/// Opens the menu, then chooses its row `item`.
fn choose(drawn: &Drawn<Host>, cx: &mut TestAppContext, item: &'static str) {
    drawn.step(cx, |window, cx| window.click("add-skill-split-menu", cx));
    drawn.step(cx, |window, cx| window.click(item, cx));
}

#[gpui_kit::test]
fn the_main_half_opens_the_add_skill_picker(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| Host::new(&[], None));
    let frame = drawn.frame(cx);
    assert_eq!(
        state(&frame, "add-skill"),
        (Some("Add skill".into()), false)
    );
    assert_eq!(
        state(&frame, "add-skill-split-menu"),
        (Some("More ways to add".into()), false)
    );
    drawn.step(cx, |window, cx| window.click("add-skill", cx));
    assert_eq!(calls(&drawn, cx), [r#"pick Workspace(WorkspaceId("web"))"#]);
}

#[gpui_kit::test]
fn the_menu_lists_from_library_import_n_found_and_ignore_all_found(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| {
        Host::new(&[("component-patterns", "component-patterns")], None)
    });
    drawn.step(cx, |window, cx| window.click("add-skill-split-menu", cx));
    let frame = drawn.frame(cx);
    assert_eq!(
        state(&frame, "menu-item-add-from-library"),
        (Some("From library…".into()), false)
    );
    assert_eq!(
        state(&frame, "menu-item-add-import-found"),
        (Some("Import 1 found…".into()), false)
    );
    assert_eq!(
        state(&frame, "menu-item-add-ignore-found"),
        (Some("Ignore all found".into()), false)
    );
    assert_eq!(readings(&frame, "Import 1 found…"), 1);
}

#[gpui_kit::test]
fn each_row_asks_for_the_picker_the_narrowed_import_or_ignoring(cx: &mut TestAppContext) {
    let offered = [("Review", "review"), ("tdd", "tdd")];
    let drawn = Drawn::open(cx, move |_, _| Host::new(&offered, None));
    choose(&drawn, cx, "menu-item-add-from-library");
    choose(&drawn, cx, "menu-item-add-import-found");
    choose(&drawn, cx, "menu-item-add-ignore-found");
    assert_eq!(
        calls(&drawn, cx),
        [
            r#"pick Workspace(WorkspaceId("web"))"#,
            r#"import {"review", "tdd"}"#,
            r#"ignore [("Review", "review"), ("tdd", "tdd")]"#,
        ]
    );
}

#[gpui_kit::test]
fn with_nothing_found_the_found_rows_are_disabled_and_do_nothing(cx: &mut TestAppContext) {
    let drawn = Drawn::open(cx, |_, _| Host::new(&[], None));
    drawn.step(cx, |window, cx| window.click("add-skill-split-menu", cx));
    let frame = drawn.frame(cx);
    assert_eq!(
        state(&frame, "menu-item-add-import-found"),
        (Some("Import found…".into()), true)
    );
    assert_eq!(
        state(&frame, "menu-item-add-ignore-found"),
        (Some("Ignore all found".into()), true)
    );
    assert!(!state(&frame, "menu-item-add-from-library").1);
    drawn.step(cx, |window, cx| {
        window.click("menu-item-add-import-found", cx)
    });
    drawn.step(cx, |window, cx| {
        window.click("menu-item-add-ignore-found", cx)
    });
    assert!(calls(&drawn, cx).is_empty());
}

#[gpui_kit::test]
fn a_missing_folder_or_a_blocking_change_makes_both_halves_inert(cx: &mut TestAppContext) {
    for inert in [Inert::Missing, Inert::Blocked] {
        let drawn = Drawn::open(cx, move |_, _| Host::new(&[("tdd", "tdd")], Some(inert)));
        let frame = drawn.frame(cx);
        assert!(state(&frame, "add-skill").1, "{inert:?}");
        assert!(state(&frame, "add-skill-split-menu").1, "{inert:?}");
        drawn.step(cx, |window, cx| window.click("add-skill", cx));
        drawn.step(cx, |window, cx| window.click("add-skill-split-menu", cx));
        let frame = drawn.frame(cx);
        assert!(node(&frame, "menu-item-add-from-library").is_none());
        assert!(calls(&drawn, cx).is_empty(), "{inert:?}");
    }
}
