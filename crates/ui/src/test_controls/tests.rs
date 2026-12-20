use super::{Holds, KEY};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use rune::a11y::{Action, ActionData};
use rune::rune_json::Value;

/// Runs the custom action whose label is `label` on `test-controls`, as assistive technology and
/// the inspector's `action` call do.
fn run(world: &mut World, label: &str) {
    let tree = world.rt.accessibility_json();
    let id = node(&tree)
        .and_then(|node| node.get("customActions")?.as_array())
        .into_iter()
        .flatten()
        .find(|action| action.get("description").and_then(Value::as_str) == Some(label))
        .and_then(|action| action.get("id")?.as_i64())
        .and_then(|id| i32::try_from(id).ok())
        .unwrap_or_else(|| panic!("test-controls has no {label:?} action"));
    let data = Some(ActionData::CustomAction(id));
    assert!(
        world
            .rt
            .accessibility_action(KEY, Action::CustomAction, data)
    );
    world.frame();
}

fn node(tree: &Value) -> Option<&Value> {
    if tree.get("key").and_then(Value::as_str) == Some(KEY) {
        return Some(tree);
    }
    tree.get("children")?.as_array()?.iter().find_map(node)
}

/// What `test-controls` tells the inspector it holds.
fn described(world: &World) -> Option<String> {
    let tree = world.rt.accessibility_json();
    let description = node(&tree)?.get("description")?.as_str()?;
    Some(description.to_owned())
}

#[test]
fn each_hold_holds_until_its_release() {
    let mut world = World::showing(Fixture::new().build());
    let shows = |world: &World, holds: Holds, text: &str| {
        assert_eq!(world.rt.state.holds, holds);
        assert_eq!(described(world).as_deref(), Some(text));
    };
    shows(&world, Holds::default(), "strip released, toast released");
    run(&mut world, "Hold the progress strip");
    let strip = Holds {
        strip: true,
        toast: false,
    };
    shows(&world, strip, "strip held, toast released");
    run(&mut world, "Hold the end toast");
    let both = Holds {
        strip: true,
        toast: true,
    };
    shows(&world, both, "strip held, toast held");
    run(&mut world, "Release the progress strip");
    let toast = Holds {
        strip: false,
        toast: true,
    };
    shows(&world, toast, "strip released, toast held");
    run(&mut world, "Release the end toast");
    shows(&world, Holds::default(), "strip released, toast released");
}

#[test]
fn the_controls_are_on_every_page() {
    let mut world = World::showing(Fixture::new().build());
    assert!(world.shows(KEY));
    world.rt.click("nav-sync");
    world.frame();
    assert!(world.shows("unported") && world.shows(KEY));
    run(&mut world, "Hold the end toast");
    assert!(world.rt.state.holds.toast);
}

#[test]
fn the_controls_act_while_the_strip_blocks_input() {
    use crate::activity::{Activity, Landing};
    let mut world = World::live();
    run(&mut world, "Hold the progress strip");
    let work = async { Ok(Landing::default()) };
    let activity = Activity::Switching {
        preset: "Review".into(),
    };
    world
        .rt
        .update(move |s, _| crate::strip::block(s, activity, work, |_, _| {}));
    world.frame();
    world.until("the change returns", |rt| {
        rt.state.gate.change == Some(crate::state::Change::Showing)
    });
    world.pass(1.0);
    assert!(world.shows("activation-strip"), "held");
    run(&mut world, "Release the progress strip");
    assert!(!world.shows("activation-strip-layer"));
    assert!(world.shows("toast-message"));
}
