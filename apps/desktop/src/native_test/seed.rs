//! The smoke world's first launch: skills in Claude Code's and the universal agents' global
//! folders and in a project, both agents chosen, every found skill imported, and the project
//! added as a workspace. It lives in the isolated home, so every runner seeds the same world.

use skillbinder_engine::Engine;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Skills by global folder under the home, then by the project's folder.
const GLOBAL: [(&str, &str); 2] = [
    (".claude/skills", "smoke-pdf"),
    (".agents/skills", "smoke-sql"),
];
const PROJECT: &str = "projects/smoke-app";
const PROJECT_SKILL: (&str, &str) = (".agents/skills", "smoke-docs");

/// Seeds the world, finishing onboarding with the agents whose folders it wrote.
pub(super) async fn world(engine: &Engine) -> anyhow::Result<()> {
    let home = engine.snapshot().await?.home;
    let home = Path::new(&home);
    for (folder, slug) in GLOBAL {
        skill(&home.join(folder), slug)?;
    }
    let project = home.join(PROJECT);
    skill(&project.join(PROJECT_SKILL.0), PROJECT_SKILL.1)?;
    let found: BTreeSet<String> = engine
        .snapshot()
        .await?
        .agents
        .into_iter()
        .filter(|agent| agent.detected)
        .filter_map(|agent| agent.global_skills_dir)
        .collect();
    anyhow::ensure!(!found.is_empty(), "the smoke world found no agent");
    engine.choose_agents(found.clone(), found).await?;
    engine.finish_onboarding(None).await?;
    let grant = engine.grant_directory(project).await?;
    engine.add_workspaces(grant.id).await?;
    let plan = engine.prepare_found_import(Vec::new()).await?.plan;
    let every = plan.items.iter().map(|item| item.candidate_id.clone());
    engine
        .apply_import(plan.id.clone(), every.collect(), false)
        .await?;
    Ok(())
}

fn skill(folder: &Path, slug: &str) -> anyhow::Result<()> {
    let directory = folder.join(slug);
    fs::create_dir_all(&directory)?;
    let text = format!("---\nname: {slug}\ndescription: A smoke world skill.\n---\n# {slug}\n");
    fs::write(directory.join("SKILL.md"), text)?;
    Ok(())
}
