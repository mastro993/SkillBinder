//! The smoke run's first launch finishes onboarding with the agents the home has. The home the
//! smoke owns, beside its data directory, is seeded first, whatever an earlier run left there:
//! skills in Claude Code's and the universal agents' global folders and in a project, every found
//! skill imported, and the project added as a workspace, so every runner reaches the same routes.
//! A given home, such as a development world's, keeps what it has, and nothing is imported.

use super::arguments::resolved_path;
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

/// Onboards the world, after seeding the home when the smoke owns it.
pub(super) async fn world(engine: &Engine, seed: bool) -> anyhow::Result<()> {
    let home = engine.snapshot().await?.home;
    let project = Path::new(&home).join(PROJECT);
    if seed {
        let home = Path::new(&home);
        for (folder, slug) in GLOBAL {
            skill(home, &home.join(folder), slug)?;
        }
        skill(home, &project.join(PROJECT_SKILL.0), PROJECT_SKILL.1)?;
    }
    let found = found(engine).await?;
    anyhow::ensure!(!found.is_empty(), "the smoke world found no agent");
    engine.choose_agents(found.clone(), found).await?;
    engine.finish_onboarding(None).await?;
    if !seed {
        return Ok(());
    }
    let grant = engine.grant_directory(project).await?;
    engine.add_workspaces(grant.id).await?;
    let plan = engine.prepare_found_import(Vec::new()).await?.plan;
    let every = plan.items.iter().map(|item| item.candidate_id.clone());
    engine
        .apply_import(plan.id.clone(), every.collect(), false)
        .await?;
    let library = engine.snapshot().await?.library;
    let held = library.map_or(0, |library| library.library.skills.len());
    anyhow::ensure!(
        held == GLOBAL.len() + 1,
        "the smoke world imported {held} skills"
    );
    Ok(())
}

/// The global skill folders of the agents the home has.
async fn found(engine: &Engine) -> anyhow::Result<BTreeSet<String>> {
    let agents = engine.snapshot().await?.agents.into_iter();
    let detected = agents.filter(|agent| agent.detected);
    Ok(detected
        .filter_map(|agent| agent.global_skills_dir)
        .collect())
}

/// Writes `<folder>/<slug>/SKILL.md`, refusing a path an earlier run's link leads out of `home`.
fn skill(home: &Path, folder: &Path, slug: &str) -> anyhow::Result<()> {
    let directory = folder.join(slug);
    let file = directory.join("SKILL.md");
    anyhow::ensure!(
        resolved_path(&file)?.starts_with(resolved_path(home)?),
        "{} leads out of the smoke home",
        file.display()
    );
    fs::create_dir_all(&directory)?;
    let text = format!("---\nname: {slug}\ndescription: A smoke world skill.\n---\n# {slug}\n");
    fs::write(file, text)?;
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn seeds_only_inside_the_home() -> anyhow::Result<()> {
        let root = std::env::temp_dir().join(format!("skillbinder-seed-{}", std::process::id()));
        let (home, outside) = (root.join("home"), root.join("outside"));
        fs::create_dir_all(&home)?;
        fs::create_dir_all(&outside)?;
        symlink(&outside, home.join(".claude"))?;
        symlink(outside.join("gone"), home.join("dangling"))?;
        let linked = skill(&home, &home.join(".claude/skills"), "smoke-pdf");
        let dangling = skill(&home, &home.join("dangling"), "smoke-sql");
        let owned = skill(&home, &home.join(".agents/skills"), "smoke-sql");
        let untouched = fs::read_dir(&outside)?.next().is_none();
        let written = home.join(".agents/skills/smoke-sql/SKILL.md").is_file();
        fs::remove_dir_all(&root)?;
        assert!(linked.is_err(), "followed a link out of the home");
        assert!(
            dangling.is_err(),
            "followed a dangling link out of the home"
        );
        assert!(untouched, "wrote outside the home");
        owned?;
        assert!(written, "a folder in the home is seeded");
        Ok(())
    }
}
