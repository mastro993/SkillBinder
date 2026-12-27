//! Application data that is not writable (criterion 2).

use super::{at, heading, step};
use crate::snapshot_query::fixture::Fixture;
use crate::testing::World;
use skillbinder_proto::OnboardingStep::{Agents, DataLocation, Import};

#[test]
fn it_says_the_data_isnt_writable_with_check_again_and_no_skip_until_it_is() {
    let steps = [(DataLocation, false), (Agents, false), (Import, false)];
    let mut snapshot = at(Fixture::new(), &steps);
    snapshot.bootstrap.data_path = "/data/SkillBinder".to_owned();
    let mut world = World::showing(snapshot);
    world.frame();
    let title = "SkillBinder can't save its data";
    assert_eq!(heading(&world), step(1, 3, title));
    assert_eq!(
        world.text_of("data-location-note").as_deref(),
        Some("/data/SkillBinder isn't writable.")
    );
    assert!(world.keys("onboarding-skip").is_empty(), "no Skip");
    assert!(!world.shows("onboarding-back"));

    world.rt.click("onboarding-check-again");
    world.frame();
    assert!(world.disabled("onboarding-check-again"), "it checks");
    world.until("the check ends", |rt| rt.state.gate.attempt.is_none());
    world.publish(at(Fixture::new(), &steps[1..]));
    assert_eq!(heading(&world), step(1, 2, "Choose your agents"));
}
