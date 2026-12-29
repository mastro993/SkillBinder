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

#[test]
fn the_picker_lists_the_folder_and_search_by_name() {
    let snapshot = Fixture::new()
        .folder("web", "Web")
        .skill("pdf", "Read PDFs.", Some("web"))
        .skill("debug", "Find bugs.", None)
        .skill("Charts", "Plot PDF data.", Some("web"))
        .build();
    let web = Some(FolderId("web".into()));
    let listed = |folder: Option<&FolderId>, search| slugs(&searched(&snapshot, folder, search));
    assert_eq!(listed(None, ""), ["Charts", "debug", "pdf"]);
    assert_eq!(listed(web.as_ref(), ""), ["Charts", "pdf"]);
    assert_eq!(listed(None, "pdf"), ["Charts", "pdf"]);
    assert_eq!(listed(None, "bug"), ["debug"]);
}
