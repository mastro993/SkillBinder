//! The found skills a place page lists (ADR 0036, design U1 to U9): those of the page's place that
//! are not in library, in the skill list's card. A found row is marked Not in library, or Ignored
//! while its slug is ignored. Add skill's menu imports or ignores them all (L7).

mod row;

/// The hover group of a found row, whose button shows while it is hovered.
const ROW_GROUP: &str = "found-row";
