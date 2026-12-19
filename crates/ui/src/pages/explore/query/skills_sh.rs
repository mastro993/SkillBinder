//! What Explore shows of a skills.sh result whose folder is not resolved yet: "In library", and
//! whether its install is refused.

use super::held_from;
use skillbinder_proto::{AppSnapshot, SkillsShResult, normalized_url};

/// Whether the library holds `result`'s `skillId` from its repository, before its folder is
/// known.
pub(crate) fn result_in_library(snapshot: &AppSnapshot, result: &SkillsShResult) -> bool {
    let url = normalized_url(&result.url);
    held_from(snapshot, &result.key, |source| {
        normalized_url(&source.url) == url
    })
    .is_some()
}

/// Whether the library holds `result`'s `skillId` from another repository or from none.
pub(crate) fn result_collides(snapshot: &AppSnapshot, result: &SkillsShResult) -> bool {
    snapshot
        .library
        .as_ref()
        .is_some_and(|library| library.keys.contains_key(&result.key))
        && !result_in_library(snapshot, result)
}
