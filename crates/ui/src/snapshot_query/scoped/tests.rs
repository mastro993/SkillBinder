use super::super::fixture::{Fixture, dirs};
use super::*;
use skillbinder_proto::WorkspaceTargets;

fn slugs(skills: &[&Skill]) -> Vec<String> {
    skills.iter().map(|skill| skill.id.to_string()).collect()
}

#[test]
fn a_workspace_lists_only_the_library_skills_it_holds_by_slug() {
    let snapshot = Fixture::new()
        .workspace("acme-web", &[".claude/skills"])
        .skill("zeta", "", None)
        .skill("Alpha", "", None)
        .skill("off", "", None)
        .ws_hold("acme-web", "zeta", WorkspaceTargets::AllAgents)
        .ws_hold("acme-web", "Alpha", dirs(&[".claude/skills"]))
        .ws_hold("acme-web", "gone", WorkspaceTargets::AllAgents)
        .build();
    let workspace = &snapshot.workspaces[0];
    assert_eq!(
        slugs(&workspace_skills(&snapshot, workspace)),
        ["Alpha", "zeta"]
    );
}
