use super::{LocalId, WorkspaceDomainError};

/// A local Git repository that has been explicitly connected to an Orbit project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeRepository {
    id: LocalId,
    project_id: LocalId,
    name: String,
    root_path: String,
}

impl CodeRepository {
    pub fn create(
        id: LocalId,
        project_id: LocalId,
        name: String,
        root_path: String,
    ) -> Result<Self, WorkspaceDomainError> {
        if name.trim().is_empty() || root_path.trim().is_empty() {
            return Err(WorkspaceDomainError::InvalidText("repositório"));
        }
        Ok(Self { id, project_id, name, root_path })
    }

    #[must_use]
    pub const fn restore(
        id: LocalId,
        project_id: LocalId,
        name: String,
        root_path: String,
    ) -> Self {
        Self { id, project_id, name, root_path }
    }
    #[must_use]
    pub const fn id(&self) -> &LocalId {
        &self.id
    }
    #[must_use]
    pub const fn project_id(&self) -> &LocalId {
        &self.project_id
    }
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
    #[must_use]
    pub fn root_path(&self) -> &str {
        &self.root_path
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeEnvironmentStatus {
    Active,
    Removed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeState {
    Clean,
    Dirty,
    Missing,
}

/// Persistent association between an initiative and one isolated Git worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeEnvironment {
    id: LocalId,
    initiative_id: LocalId,
    repository_id: LocalId,
    branch: String,
    worktree_path: String,
    status: CodeEnvironmentStatus,
    created_at_epoch_millis: i64,
}

impl CodeEnvironment {
    pub fn create(
        id: LocalId,
        initiative_id: LocalId,
        repository_id: LocalId,
        branch: String,
        worktree_path: String,
        created_at_epoch_millis: i64,
    ) -> Result<Self, WorkspaceDomainError> {
        if branch.trim().is_empty() || worktree_path.trim().is_empty() {
            return Err(WorkspaceDomainError::InvalidText("ambiente de código"));
        }
        Ok(Self {
            id,
            initiative_id,
            repository_id,
            branch,
            worktree_path,
            status: CodeEnvironmentStatus::Active,
            created_at_epoch_millis,
        })
    }
    #[must_use]
    pub const fn restore(
        id: LocalId,
        initiative_id: LocalId,
        repository_id: LocalId,
        branch: String,
        worktree_path: String,
        status: CodeEnvironmentStatus,
        created_at_epoch_millis: i64,
    ) -> Self {
        Self {
            id,
            initiative_id,
            repository_id,
            branch,
            worktree_path,
            status,
            created_at_epoch_millis,
        }
    }
    #[must_use]
    pub fn mark_removed(&self) -> Self {
        Self { status: CodeEnvironmentStatus::Removed, ..self.clone() }
    }
    #[must_use]
    pub const fn id(&self) -> &LocalId {
        &self.id
    }
    #[must_use]
    pub const fn initiative_id(&self) -> &LocalId {
        &self.initiative_id
    }
    #[must_use]
    pub const fn repository_id(&self) -> &LocalId {
        &self.repository_id
    }
    #[must_use]
    pub fn branch(&self) -> &str {
        &self.branch
    }
    #[must_use]
    pub fn worktree_path(&self) -> &str {
        &self.worktree_path
    }
    #[must_use]
    pub const fn status(&self) -> CodeEnvironmentStatus {
        self.status
    }
    #[must_use]
    pub const fn created_at_epoch_millis(&self) -> i64 {
        self.created_at_epoch_millis
    }
}
