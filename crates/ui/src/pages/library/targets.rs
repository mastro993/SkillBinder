//! Whether the active preset holds a library skill for an agent row's agents.

use skillbinder_proto::Targets;

/// Whether `targets` hold the skill for any of `ids`.
pub(crate) fn held(targets: Option<&Targets>, ids: &[String]) -> bool {
    targets.is_some_and(|targets| ids.iter().any(|id| targets.includes(id)))
}
