//! Not synced yet: both sides' skills, each with its kind and why, and Discard.

use super::*;

#[test]
fn it_lists_each_sides_skills_with_their_kind_and_why() {
    let mut snapshot = to_push();
    snapshot.sync.state = SyncState::NeedsSync;
    snapshot.sync.incoming = incoming(vec![changed("notes", ChangeKind::Removed, Reason::Outside)]);
    let world = sync(snapshot);
    assert_eq!(
        text(&world, "sync-pending-title").as_deref(),
        Some("Not synced yet")
    );
    let cases = [
        ("sync-local", "docx", "Added", "Installed from Explore"),
        (
            "sync-local",
            "pdf",
            "Changed",
            "Changed outside SkillBinder",
        ),
        (
            "sync-incoming",
            "notes",
            "Removed",
            "Removed outside SkillBinder",
        ),
    ];
    for (group, slug, kind, why) in cases {
        let mark = format!("{group}-kind-{slug}");
        assert_eq!(world.name_of(&mark).as_deref(), Some(kind));
        assert_eq!(world.help_of(&mark).as_deref(), Some(kind));
        let shown = text(&world, &format!("{group}-why-{slug}"));
        assert_eq!(shown.as_deref(), Some(why));
        assert!(!world.shows(&format!("{group}-both-{slug}")));
    }
    let heads = ["sync-local-device", "sync-local-end", "sync-incoming-end"];
    let heads = heads.map(|key| text(&world, key));
    let heads = heads.each_ref().map(|head| head.as_deref());
    let expected = [Some(DEVICE), Some("Not pushed"), Some("Not pulled")];
    assert_eq!(heads, expected);
    assert!(world.shows("sync-local-device-tag"));
    assert!(!world.shows("sync-incoming-device-tag"));
    let discards = world.keys("sync-discard-");
    assert_eq!(discards, ["sync-discard-docx", "sync-discard-pdf"]);
}

#[test]
fn it_hides_while_nothing_waits() {
    let mut world = sync(to_push());
    assert!(world.shows("sync-pending"));
    world.publish(connected(SyncState::Synced));
    assert!(!world.shows("sync-pending") && !world.shows("sync-pending-title"));
}

#[test]
fn discard_shows_while_its_row_is_hovered_or_it_holds_focus() {
    let mut world = sync(to_push());
    let shown = |world: &World| {
        let elements = world.rt.elements();
        let button = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("sync-discard-pdf"));
        button.map_or(0.0, |button| button.opacity)
    };
    world.pass(0.5);
    assert!(shown(&world) < 0.1, "at rest it is out of sight");
    let Some((x, y)) = world.rt.find("sync-local-slug-pdf") else {
        panic!("the row shows");
    };
    world.rt.pointer_move(x, y);
    world.pass(0.5);
    assert!(shown(&world) > 0.9, "under the pointer");
    world.rt.pointer_move(0.0, 0.0);
    world.pass(0.5);
    assert!(shown(&world) < 0.1);
    world.rt.update(|_, tx| tx.focus("sync-discard-pdf", true));
    world.pass(0.5);
    assert!(shown(&world) > 0.9, "holding the keyboard's focus");
}

#[test]
fn a_skill_changed_on_both_sides_is_tagged_and_says_which_side_was_chosen() {
    let mut world = sync(conflicted());
    for key in ["sync-local-both-pdf", "sync-incoming-both-sql"] {
        assert!(world.shows(key), "{key}");
    }
    assert!(!world.shows("sync-local-both-docx"));
    assert!(!world.shows("sync-incoming-chosen-pdf"));
    click(&mut world, "sync-main");
    click(&mut world, "sync-resolve-pdf-local");
    click(&mut world, "sync-resolve-sql-remote");
    let chosen = |world: &World, slug| text(world, &format!("sync-incoming-chosen-{slug}"));
    assert_eq!(
        chosen(&world, "pdf").as_deref(),
        Some("Keeping this device's")
    );
    assert_eq!(chosen(&world, "sql").as_deref(), Some("Taking this one"));
}
