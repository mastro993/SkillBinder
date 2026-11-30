//! A source cache that a killed Git process left holding its locks is discarded and cloned again
//! at its next use, so the source's checks and updates keep working. Every source is a local
//! repository.
#![expect(
    clippy::unwrap_used,
    reason = "Test assertions report fixture and operation failures."
)]
#[path = "support/publisher.rs"]
mod publisher;
#[path = "support/fixture.rs"]
mod support;

use publisher::Publisher;
use skillbinder_engine::Engine;
use skillbinder_proto::{SkillId, UpdateCheck, UpdateOutcome};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use support::Fixture;

/// The locks Git takes in a cache: fetch's `shallow.lock`, checkout's `index.lock`, and the lock
/// of the ref the fetched commit is kept in.
const LOCKS: [&str; 3] = ["shallow.lock", "index.lock", "refs/skillbinder/source.lock"];

fn review() -> SkillId {
    SkillId("review".into())
}

/// The one cache under `source-cache/<user>`.
fn cache(fixture: &Fixture, user: &str) -> PathBuf {
    let entries: Vec<_> = fs::read_dir(fixture.data.join("source-cache").join(user))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries.len(), 1, "{entries:?}");
    entries[0].clone()
}

/// Leaves `cache` as a Git process killed while working in it would.
fn leave_locks(cache: &Path) {
    for lock in LOCKS {
        let path = cache.join(lock);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
}

async fn check(engine: &Engine) -> UpdateCheck {
    assert!(engine.check_updates(Duration::ZERO).await.unwrap());
    engine.snapshot().await.unwrap().updates[&review()]
        .check
        .clone()
}

#[tokio::test]
async fn a_cache_left_locked_is_cloned_again_and_checks_and_updates_succeed() {
    let fixture = Fixture::new();
    let engine = fixture.ready().await;
    let publisher = Publisher::new(fixture.workspace.with_file_name("publisher"));
    publisher.publish("review", "review", "first");
    engine
        .install_skill(publisher.skill("review", "review"))
        .await
        .unwrap();
    // The first check and update fill their caches, so the next ones reuse them.
    assert_eq!(check(&engine).await, UpdateCheck::UpToDate);
    engine.update_skills(vec![review()]).await.unwrap();
    let (checks, updates) = (cache(&fixture, "check"), cache(&fixture, "update"));

    leave_locks(&checks);
    leave_locks(&updates);
    publisher.publish("review", "review", "second");
    assert_eq!(check(&engine).await, UpdateCheck::Available);
    let outcome = engine.update_skills(vec![review()]).await.unwrap();
    assert_eq!(
        outcome,
        UpdateOutcome {
            updated: vec![review()],
            failed: Vec::new(),
        }
    );
    let text = fs::read_to_string(fixture.data.join("library/skills/review/SKILL.md")).unwrap();
    assert!(text.contains("second"), "{text}");
    for lock in LOCKS {
        assert!(!checks.join(lock).exists(), "{lock}");
        assert!(!updates.join(lock).exists(), "{lock}");
    }

    // Each discarded cache is logged once, and no check failed.
    assert_eq!(check(&engine).await, UpdateCheck::UpToDate);
    engine.shutdown().await.unwrap();
    let log = fs::read_to_string(fixture.data.join("logs/skillbinder.log")).unwrap();
    let discarded: Vec<_> = log
        .lines()
        .filter(|line| line.contains(" source cache discarded "))
        .collect();
    assert_eq!(discarded.len(), 2, "{log}");
    for line in discarded {
        assert!(line.contains(" WARN  update "), "{line}");
        assert!(
            line.ends_with(" locks=index.lock,refs/skillbinder/source.lock,shallow.lock"),
            "{line}"
        );
    }
    assert!(!log.contains(" source check failed "), "{log}");
}
