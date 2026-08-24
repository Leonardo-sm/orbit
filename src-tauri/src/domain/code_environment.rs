use super::{LocalId, WorkspaceDomainError};

/// A local Git repository explicitly imported as an Orbit Project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeRepository {
    id: LocalId,
    name: String,
    root_path: String,
}

impl CodeRepository {
    pub fn create(
        id: LocalId,
        name: String,
        root_path: String,
    ) -> Result<Self, WorkspaceDomainError> {
        if name.trim().is_empty() || root_path.trim().is_empty() {
            return Err(WorkspaceDomainError::InvalidText("project"));
        }
        Ok(Self { id, name, root_path })
    }
    #[must_use]
    pub const fn restore(id: LocalId, name: String, root_path: String) -> Self {
        Self { id, name, root_path }
    }
    #[must_use]
    pub const fn id(&self) -> &LocalId {
        &self.id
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeChange {
    id: LocalId,
    project_id: LocalId,
    title: String,
    branch: String,
    worktree_path: String,
    status: CodeEnvironmentStatus,
    created_at_epoch_millis: i64,
}

impl CodeChange {
    pub fn create(
        id: LocalId,
        project_id: LocalId,
        title: String,
        branch: String,
        worktree_path: String,
        created_at_epoch_millis: i64,
    ) -> Result<Self, WorkspaceDomainError> {
        if title.trim().is_empty() || branch.trim().is_empty() || worktree_path.trim().is_empty() {
            return Err(WorkspaceDomainError::InvalidText("code change"));
        }
        Ok(Self {
            id,
            project_id,
            title,
            branch,
            worktree_path,
            status: CodeEnvironmentStatus::Active,
            created_at_epoch_millis,
        })
    }
    pub const fn restore(
        id: LocalId,
        project_id: LocalId,
        title: String,
        branch: String,
        worktree_path: String,
        status: CodeEnvironmentStatus,
        created_at_epoch_millis: i64,
    ) -> Self {
        Self { id, project_id, title, branch, worktree_path, status, created_at_epoch_millis }
    }
    pub const fn id(&self) -> &LocalId {
        &self.id
    }
    pub const fn project_id(&self) -> &LocalId {
        &self.project_id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn branch(&self) -> &str {
        &self.branch
    }
    pub fn worktree_path(&self) -> &str {
        &self.worktree_path
    }
    pub const fn status(&self) -> CodeEnvironmentStatus {
        self.status
    }
    pub const fn created_at_epoch_millis(&self) -> i64 {
        self.created_at_epoch_millis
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkType {
    Feature,
    Bug,
    Refactor,
    Chore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkStatus {
    Active,
    Completed,
    Archived,
}

/// Optional coordination boundary spanning one or more imported Projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItem {
    id: LocalId,
    title: String,
    objective: String,
    work_type: WorkType,
    status: WorkStatus,
    created_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}

impl WorkItem {
    pub fn create(
        id: LocalId,
        title: String,
        objective: String,
        work_type: WorkType,
        now: i64,
    ) -> Result<Self, WorkspaceDomainError> {
        if title.trim().is_empty() || objective.trim().is_empty() {
            return Err(WorkspaceDomainError::InvalidText("work"));
        }
        Ok(Self {
            id,
            title,
            objective,
            work_type,
            status: WorkStatus::Active,
            created_at_epoch_millis: now,
            updated_at_epoch_millis: now,
        })
    }
    pub const fn restore(
        id: LocalId,
        title: String,
        objective: String,
        work_type: WorkType,
        status: WorkStatus,
        created_at_epoch_millis: i64,
        updated_at_epoch_millis: i64,
    ) -> Self {
        Self {
            id,
            title,
            objective,
            work_type,
            status,
            created_at_epoch_millis,
            updated_at_epoch_millis,
        }
    }
    pub const fn id(&self) -> &LocalId {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn objective(&self) -> &str {
        &self.objective
    }
    pub const fn work_type(&self) -> WorkType {
        self.work_type
    }
    pub const fn status(&self) -> WorkStatus {
        self.status
    }
    pub const fn created_at_epoch_millis(&self) -> i64 {
        self.created_at_epoch_millis
    }
    pub const fn updated_at_epoch_millis(&self) -> i64 {
        self.updated_at_epoch_millis
    }
}
