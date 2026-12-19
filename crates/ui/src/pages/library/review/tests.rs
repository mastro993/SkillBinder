use super::*;
use crate::snapshot_query::fixture::Fixture;
use skillbinder_proto::{CopyState, ManagedCopy, SkillId};

#[test]
fn every_copy_that_needs_attention_waits() {
    let copy = |slug: &str, state| ManagedCopy {
        skill: SkillId(slug.to_owned()),
        directory: "/h/.claude/skills".to_owned(),
        state,
    };
    let reason = || "No access.".to_owned();
    let mut snapshot = Fixture::new().build();
    let library = snapshot.library.as_mut().unwrap_or_else(|| unreachable!());
    library.copies = vec![
        copy("applied", CopyState::Applied),
        copy("skipped", CopyState::Skipped),
        copy("conflict", CopyState::Conflict),
        copy("edited", CopyState::Edited { active: false }),
        copy("unwritten", CopyState::NotApplied(reason())),
        copy("kept", CopyState::NotRemoved(reason())),
    ];
    assert_eq!(waiting_copies(&snapshot), 4);
}
