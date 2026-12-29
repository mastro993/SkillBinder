//! A skill both devices changed to different versions (ADR 0039): Sync refuses until it has a
//! choice for each, keeps the version chosen, and History can restore the other. Both devices
//! share one local bare remote.
#![expect(
    clippy::unwrap_used,
    reason = "Test assertions report fixture and operation failures."
)]
#[path = "support/device.rs"]
mod device;
#[path = "support/pair.rs"]
mod pair;
#[path = "support/fixture.rs"]
mod support;

use device::git;
use pair::Pair;
use skillbinder_proto::{
    ChangeKind, ChangedSkill, Choice, Conflict, ConflictSide, Reason, Side, SkillId, SyncAction,
    SyncSnapshot, SyncState, VersionChoice,
};
use std::collections::BTreeMap;

/// Studio Mac pushes its `alpha`, and Laptop changes its own without pulling it.
async fn conflicting() -> Pair {
    let pair = Pair::new().await;
    pair.studio.edit("alpha", "Studio's alpha");
    pair.studio
        .engine
        .synchronize(SyncAction::Push)
        .await
        .unwrap();
    pair.laptop.edit("alpha", "Laptop's alpha");
    pair
}

/// `side` for each skill changed on both sides, chosen between the versions `shown` lists.
fn choose(shown: &SyncSnapshot, side: Side) -> BTreeMap<String, VersionChoice> {
    let chosen = |conflict: &Conflict| (conflict.slug.clone(), conflict.keep(side));
    shown.conflicts.iter().map(chosen).collect()
}

#[tokio::test]
async fn sync_refuses_until_each_skill_changed_on_both_sides_has_a_choice() {
    let pair = conflicting().await;
    pair.laptop.edit("beta", "Laptop's beta");
    let conflict = pair.laptop.refresh().await;
    assert_eq!(conflict.state, SyncState::NeedsResolve);
    let [
        Conflict {
            slug,
            local,
            remote,
        },
    ] = &conflict.conflicts[..]
    else {
        panic!("one conflict: {:?}", conflict.conflicts);
    };
    assert_eq!(slug, "alpha");
    let changed = |device: Option<&str>, at, version: &String| ConflictSide {
        kind: ChangeKind::Changed,
        reason: Some(Reason::Outside),
        device: device.map(str::to_owned),
        at,
        version: version.clone(),
    };
    assert_eq!(*local, changed(None, None, &local.version));
    assert_eq!(
        *remote,
        changed(Some("Studio Mac"), remote.at, &remote.version)
    );
    assert!(remote.at.is_some());
    // Each side names its version, the skill directory's and the record's mode and id.
    assert!(local.version.contains("040000:"), "{}", local.version);
    assert_ne!(local.version, remote.version);

    let published = pair.published();
    let missing = "Choose which version to keep of each skill changed on both sides.";
    let refused = pair.laptop.engine.synchronize(SyncAction::Sync).await;
    assert_eq!(refused.unwrap_err().message, missing);
    let refused = pair.laptop.engine.resolve_sync(BTreeMap::new()).await;
    assert_eq!(refused.unwrap_err().message, missing);
    let mut stale = choose(&conflict, Side::Local);
    stale.insert("beta".into(), stale["alpha"].clone());
    let refused = pair.laptop.engine.resolve_sync(stale).await;
    assert_eq!(
        refused.unwrap_err().message,
        "The skills changed on both sides changed. Choose again."
    );
    // Nothing was written: the change still waits, and the remote is as it was.
    assert_eq!(pair.published(), published);
    assert!(pair.laptop.sync().await.uncommitted);
    assert_eq!(pair.laptop.body("alpha").unwrap(), "Laptop's alpha");
}

#[tokio::test]
async fn keeping_this_device_s_version_publishes_it_and_the_remote_s_stays_restorable() {
    let pair = conflicting().await;
    let shown = pair.laptop.refresh().await;
    let synced = (pair.laptop.engine)
        .resolve_sync(choose(&shown, Side::Local))
        .await
        .unwrap();
    assert_eq!(synced.state, SyncState::Synced);
    assert_eq!(pair.laptop.body("alpha").unwrap(), "Laptop's alpha");
    assert_eq!(pair.published(), pair.laptop.head());

    pair.studio
        .engine
        .synchronize(SyncAction::Pull)
        .await
        .unwrap();
    assert_eq!(pair.studio.body("alpha").unwrap(), "Laptop's alpha");
    for side in [&pair.studio, &pair.laptop] {
        let history = side.history().await;
        assert_eq!(history[0].device.as_deref(), Some("Laptop"));
        assert_eq!(
            history[0].skills,
            [ChangedSkill {
                slug: "alpha".into(),
                kind: ChangeKind::Changed,
                reason: Some(Reason::Outside),
            }]
        );
        assert_eq!(
            history[0].choices,
            [Choice {
                slug: "alpha".into(),
                side: Side::Local,
                device: Some("Laptop".into()),
                unpicked: None,
            }]
        );
        assert_eq!(history[1].device.as_deref(), Some("Studio Mac"));
    }
    // The studio's version is in its own commit, which History restores.
    let studio = pair.studio.history().await[1].commit.clone();
    (pair.studio.engine)
        .restore_skill(SkillId("alpha".into()), studio)
        .await
        .unwrap();
    assert_eq!(pair.studio.body("alpha").unwrap(), "Studio's alpha");
}

#[tokio::test]
async fn taking_the_remote_s_version_keeps_this_device_s_restorable_from_the_merge() {
    let pair = conflicting().await;
    let shown = pair.laptop.refresh().await;
    let synced = (pair.laptop.engine)
        .resolve_sync(choose(&shown, Side::Remote))
        .await
        .unwrap();
    assert_eq!(synced.state, SyncState::Synced);
    assert_eq!(pair.laptop.body("alpha").unwrap(), "Studio's alpha");
    let subject = git(&pair.laptop.library(), &["log", "-1", "--format=%s"]);
    assert_eq!(subject.trim(), "Laptop: sync with the remote");

    let merge = pair.laptop.history().await.remove(0);
    assert!(merge.skills.is_empty());
    let [choice] = &merge.choices[..] else {
        panic!("one choice: {:?}", merge.choices);
    };
    assert_eq!(
        (choice.side, choice.device.as_deref()),
        (Side::Remote, Some("Studio Mac"))
    );
    let unpicked = choice.unpicked.clone().unwrap();
    let second = git(&pair.laptop.library(), &["rev-parse", "HEAD^2"]);
    assert_eq!(unpicked, second.trim());
    (pair.laptop.engine)
        .restore_skill(SkillId("alpha".into()), unpicked)
        .await
        .unwrap();
    assert_eq!(pair.laptop.body("alpha").unwrap(), "Laptop's alpha");
}

const CHANGED: &str = "The skills changed on both sides changed. Choose again.";

/// Another version of `alpha` reaches the remote after Laptop's last check.
async fn pushed_since(pair: &Pair) {
    pair.studio.edit("alpha", "Studio's newer alpha");
    pair.studio
        .engine
        .synchronize(SyncAction::Push)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_choice_made_before_a_newer_push_of_the_skill_is_refused_and_asked_again() {
    for side in [Side::Local, Side::Remote] {
        let pair = conflicting().await;
        let shown = pair.laptop.refresh().await;
        pushed_since(&pair).await;
        let (published, head) = (pair.published(), pair.laptop.head());
        let refused = (pair.laptop.engine)
            .resolve_sync(choose(&shown, side))
            .await;
        assert_eq!(refused.unwrap_err().message, CHANGED, "{side:?}");
        // Nothing was committed or pushed, and the library still holds this device's version.
        assert_eq!(pair.published(), published);
        assert_eq!(pair.laptop.head(), head);
        assert_eq!(pair.laptop.body("alpha").unwrap(), "Laptop's alpha");

        // The versions now shown are the current ones, and a choice between them syncs.
        let current = pair.laptop.sync().await;
        assert_ne!(current.conflicts, shown.conflicts);
        let synced = (pair.laptop.engine)
            .resolve_sync(choose(&current, side))
            .await
            .unwrap();
        assert_eq!(synced.state, SyncState::Synced);
        let kept = match side {
            Side::Local => "Laptop's alpha",
            Side::Remote => "Studio's newer alpha",
        };
        assert_eq!(pair.laptop.body("alpha").unwrap(), kept);
    }
}

#[tokio::test]
async fn a_choice_made_before_this_device_s_version_changed_again_is_refused() {
    let pair = conflicting().await;
    let shown = pair.laptop.refresh().await;
    pair.laptop.edit("alpha", "Laptop's newer alpha");
    let refused = (pair.laptop.engine)
        .resolve_sync(choose(&shown, Side::Local))
        .await;
    assert_eq!(refused.unwrap_err().message, CHANGED);
    assert_eq!(pair.laptop.body("alpha").unwrap(), "Laptop's newer alpha");
}

#[tokio::test]
async fn a_newer_push_of_another_skill_leaves_the_choice_standing() {
    let pair = conflicting().await;
    let shown = pair.laptop.refresh().await;
    pair.studio.edit("beta", "Studio's beta");
    pair.studio
        .engine
        .synchronize(SyncAction::Push)
        .await
        .unwrap();
    let synced = (pair.laptop.engine)
        .resolve_sync(choose(&shown, Side::Local))
        .await
        .unwrap();
    assert_eq!(synced.state, SyncState::Synced);
    assert_eq!(pair.laptop.body("alpha").unwrap(), "Laptop's alpha");
    assert_eq!(pair.laptop.body("beta").unwrap(), "Studio's beta");
}

#[tokio::test]
async fn a_choice_is_refused_once_the_sides_no_longer_both_have_changes() {
    // This device's change is put back by hand, so a Sync would only take a newer push.
    let pair = conflicting().await;
    let shown = pair.laptop.refresh().await;
    git(&pair.laptop.library(), &["checkout", "--", "skills/alpha"]);
    pushed_since(&pair).await;
    let before = pair.laptop.body("alpha");
    let refused = (pair.laptop.engine)
        .resolve_sync(choose(&shown, Side::Local))
        .await;
    assert_eq!(refused.unwrap_err().message, CHANGED);
    assert_eq!(pair.laptop.body("alpha"), before);

    // The remote's change is taken back, so a Sync would only publish this device's version.
    let pair = conflicting().await;
    let shown = pair.laptop.refresh().await;
    git(&pair.remote, &["update-ref", "refs/heads/main", "main~1"]);
    let published = pair.published();
    let refused = (pair.laptop.engine)
        .resolve_sync(choose(&shown, Side::Remote))
        .await;
    assert_eq!(refused.unwrap_err().message, CHANGED);
    assert_eq!(pair.published(), published);
}
