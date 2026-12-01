//! Activation operations: they change your agents' or a workspace's skill directories, so each
//! scans again once it lands. Those that can write many copies publish how far they have got.

use crate::Client;
use skillbinder_proto::*;
use std::collections::BTreeSet;

impl Client {
    /// Applies preset or membership edits, publishing their progress while they run. One that
    /// wrote or removed copies scans again, so Scan for skills' count and the copies' warning
    /// glyphs show them.
    pub async fn change_organization(
        &self,
        change: OrganizationChange,
    ) -> AppResult<LibrarySnapshot> {
        let before = self
            .snapshot()
            .library
            .as_ref()
            .map(|old| old.copies.clone());
        let changed = self
            .tracked(self.shared.engine.change_organization(change))
            .await;
        let library = self.refresh_preserving_outcome(changed).await?;
        if before.as_ref() != Some(&library.copies) {
            self.spawn_scan();
        }
        Ok(library)
    }
    /// Applies a plan to the ticked skills `selection` with durable replay and outcome retention,
    /// publishing its progress while it runs, then scans again so the imported skills are found
    /// in the library; that scan's completion checks their sources.
    pub async fn apply_import(
        &self,
        plan: PlanId,
        selection: Vec<CandidateId>,
        acknowledge_invalid: bool,
    ) -> AppResult<ImportOutcome> {
        let applied = self
            .tracked(
                self.shared
                    .engine
                    .apply_import(plan, selection, acknowledge_invalid),
            )
            .await;
        let outcome = self.refresh_preserving_outcome(applied).await?;
        self.spawn_scan();
        Ok(outcome)
    }
    /// Replaces or keeps a conflicting, kept, or edited copy, then scans again.
    pub async fn resolve_copy(&self, copy: &ManagedCopy, choice: CopyChoice) -> AppResult<()> {
        let resolved = self
            .shared
            .engine
            .resolve_copy(copy.directory.clone(), copy.skill.clone(), choice)
            .await;
        self.refresh_preserving_outcome(resolved).await?;
        self.spawn_scan();
        Ok(())
    }
    /// Adds library skills to the active preset or a workspace as one change, publishing its
    /// progress while it runs, then scans again once.
    pub async fn add_skills(&self, change: AddSkills) -> AppResult<()> {
        let added = self.tracked(self.shared.engine.add_skills(change)).await;
        self.refresh_preserving_outcome(added).await?;
        self.spawn_scan();
        Ok(())
    }
    /// Holds a library skill in a workspace for `targets`, or deactivates it there with `None`,
    /// then scans again so the workspace's found skills show its copies.
    pub async fn set_workspace_skill(
        &self,
        workspace: WorkspaceId,
        skill: SkillId,
        targets: Option<WorkspaceTargets>,
    ) -> AppResult<()> {
        let set = self
            .shared
            .engine
            .set_workspace_skill(workspace, skill, targets)
            .await;
        self.refresh_preserving_outcome(set).await?;
        self.spawn_scan();
        Ok(())
    }
    /// Turns the agents reading the global skill directories `dirs` on or off, publishing the
    /// progress of turning them on, then scans and reads plugins again, since your agents decide
    /// what both read.
    pub async fn set_agents_chosen(&self, dirs: BTreeSet<String>, chosen: bool) -> AppResult<()> {
        let set = self
            .tracked(self.shared.engine.set_agents_chosen(dirs, chosen))
            .await;
        self.refresh_preserving_outcome(set).await?;
        self.spawn_scan();
        self.spawn_plugin_read();
        Ok(())
    }
    /// Tries again every directory where a held skill is not applied, then scans again.
    pub async fn retry_copies(&self) -> AppResult<()> {
        let retried = self.shared.engine.retry_copies().await;
        self.refresh_preserving_outcome(retried).await?;
        self.spawn_scan();
        Ok(())
    }
}
