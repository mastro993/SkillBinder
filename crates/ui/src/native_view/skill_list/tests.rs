use super::super::skill_picker::{Place, Resolved};
use super::super::snapshot_query::fixture::places;
use super::*;

#[test]
fn the_nothing_on_line_names_the_place_and_a_workspace_without_agents() {
    let snapshot = places().build();
    let lines: Vec<Option<String>> = snapshot
        .workspaces
        .iter()
        .map(|workspace| ListProfile::Workspace(workspace).nothing_on())
        .collect();
    assert_eq!(
        lines,
        [
            Some("No skills on in atlas-web".to_owned()),
            Some("No skills on in orbit-api".to_owned()),
            Some("No skills on in docs-site · No agents here yet".to_owned()),
        ]
    );
    let claude = Place::Agent("claude-code".to_owned());
    let Some(Resolved::Agents { row, ids }) = Resolved::of(&snapshot, &claude) else {
        unreachable!("Claude Code has a page");
    };
    let agents = ListProfile::Agents {
        place: claude,
        row,
        ids,
    };
    assert_eq!(
        agents.nothing_on().as_deref(),
        Some("No skills on in Claude Code")
    );
    assert_eq!(ListProfile::Library { folder: None }.nothing_on(), None);
}
