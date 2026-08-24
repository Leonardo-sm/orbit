use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    domain::{
        CodeChange, CodeEnvironment, CodeRepository, LocalId, WorkItem, WorkStatus, WorkType,
        WorktreeState,
    },
    infrastructure::{CodeEnvironmentStoreError, GitCli, GitCliError, SqliteCodeEnvironmentStore},
};

const PREVIEW_TTL_MILLIS: i64 = 5 * 60 * 1000;

/// Rust-owned use cases for Git environments. It is the sole caller of Git.
pub struct CodeEnvironmentService {
    store: SqliteCodeEnvironmentStore,
    git: GitCli,
    worktree_root: PathBuf,
    previews: Mutex<HashMap<String, PendingPreview>>,
    import_previews: Mutex<HashMap<String, PendingRepositoryImport>>,
    change_previews: Mutex<HashMap<String, PendingCodeChangePreview>>,
}

#[derive(Debug, Clone)]
struct PendingRepositoryImport {
    name: String,
    root: PathBuf,
    branch: String,
    state: WorktreeState,
    existing_repository_id: Option<String>,
    expires_at: i64,
}

#[derive(Debug, Clone)]
struct PendingCodeChangePreview {
    change_id: LocalId,
    project: CodeRepository,
    title: String,
    branch: String,
    target: PathBuf,
    expires_at: i64,
}

#[derive(Debug, Clone)]
struct PendingPreview {
    kind: PreviewKind,
    initiative_id: LocalId,
    repository: CodeRepository,
    branch: String,
    target: PathBuf,
    expires_at: i64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewKind {
    Create,
    Remove,
}

#[derive(Debug, Clone)]
pub struct RepositorySummary {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub state: WorktreeState,
}
#[derive(Debug, Clone)]
pub struct RepositoryImportPreview {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub state: WorktreeState,
    pub already_imported: bool,
    pub expires_at_epoch_millis: i64,
}
#[derive(Debug, Clone)]
pub struct EnvironmentSummary {
    pub id: String,
    pub initiative_id: String,
    pub repository_name: String,
    pub branch: String,
    pub state: WorktreeState,
}
#[derive(Debug, Clone)]
pub struct CodeChangeSummary {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub branch: String,
    pub state: WorktreeState,
}
#[derive(Debug, Clone)]
pub struct CodeChangePreview {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub title: String,
    pub branch: String,
    pub expires_at_epoch_millis: i64,
}
#[derive(Debug, Clone)]
pub struct WorktreeContextSummary {
    pub id: String,
    pub project_name: String,
    pub branch: String,
    pub state: WorktreeState,
}
#[derive(Debug, Clone)]
pub struct WorkSummary {
    pub id: String,
    pub title: String,
    pub objective: String,
    pub work_type: WorkType,
    pub status: WorkStatus,
    pub project_ids: Vec<String>,
    pub updated_at_epoch_millis: i64,
}
#[derive(Debug, Clone)]
pub struct ChangePreview {
    pub id: String,
    pub action: &'static str,
    pub branch: String,
    pub repository_name: String,
    pub expires_at_epoch_millis: i64,
    pub state: WorktreeState,
}

impl CodeEnvironmentService {
    pub fn new(store: SqliteCodeEnvironmentStore, worktree_root: PathBuf) -> Self {
        Self {
            store,
            git: GitCli,
            worktree_root,
            previews: Mutex::new(HashMap::new()),
            import_previews: Mutex::new(HashMap::new()),
            change_previews: Mutex::new(HashMap::new()),
        }
    }
    pub fn connect_repository(
        &self,
        project_id: &LocalId,
        candidate: &Path,
    ) -> Result<RepositorySummary, CodeEnvironmentUseCaseError> {
        let inspection = self.git.inspect(candidate).map_err(CodeEnvironmentUseCaseError::Git)?;
        let repository = CodeRepository::create(
            LocalId::generate("project"),
            inspection.name.clone(),
            inspection.root.to_string_lossy().to_string(),
        )
        .map_err(CodeEnvironmentUseCaseError::Domain)?;
        self.store.save_repository(&repository).map_err(CodeEnvironmentUseCaseError::Store)?;
        self.store
            .save_legacy_repository(project_id, &repository)
            .map_err(CodeEnvironmentUseCaseError::Store)?;
        Ok(RepositorySummary {
            id: repository.id().as_str().to_owned(),
            name: inspection.name,
            branch: inspection.branch,
            state: inspection.state,
        })
    }
    pub fn preview_repository_import(
        &self,
        candidate: &Path,
    ) -> Result<RepositoryImportPreview, CodeEnvironmentUseCaseError> {
        let inspection = self.git.inspect(candidate).map_err(CodeEnvironmentUseCaseError::Git)?;
        let root = inspection.root.to_string_lossy().to_string();
        let existing =
            self.store.repository_by_root(&root).map_err(CodeEnvironmentUseCaseError::Store)?;
        let id = LocalId::generate("project-import").as_str().to_owned();
        let expires_at = now() + PREVIEW_TTL_MILLIS;
        self.import_previews.lock().map_err(|_| CodeEnvironmentUseCaseError::Unavailable)?.insert(
            id.clone(),
            PendingRepositoryImport {
                name: inspection.name.clone(),
                root: inspection.root,
                branch: inspection.branch.clone(),
                state: inspection.state,
                existing_repository_id: existing
                    .as_ref()
                    .map(|value| value.id().as_str().to_owned()),
                expires_at,
            },
        );
        Ok(RepositoryImportPreview {
            id,
            name: inspection.name,
            branch: inspection.branch,
            state: inspection.state,
            already_imported: existing.is_some(),
            expires_at_epoch_millis: expires_at,
        })
    }
    pub fn confirm_repository_import(
        &self,
        preview_id: &str,
    ) -> Result<RepositorySummary, CodeEnvironmentUseCaseError> {
        let preview = self
            .import_previews
            .lock()
            .map_err(|_| CodeEnvironmentUseCaseError::Unavailable)?
            .remove(preview_id)
            .ok_or(CodeEnvironmentUseCaseError::PreviewMissing)?;
        if now() > preview.expires_at {
            return Err(CodeEnvironmentUseCaseError::PreviewExpired);
        }
        if let Some(existing_id) = preview.existing_repository_id {
            return self.repository_by_id(
                &LocalId::new(existing_id).map_err(CodeEnvironmentUseCaseError::Domain)?,
            );
        }
        let repository = CodeRepository::create(
            LocalId::generate("project"),
            preview.name,
            preview.root.to_string_lossy().to_string(),
        )
        .map_err(CodeEnvironmentUseCaseError::Domain)?;
        self.store.save_repository(&repository).map_err(CodeEnvironmentUseCaseError::Store)?;
        Ok(RepositorySummary {
            id: repository.id().as_str().to_owned(),
            name: repository.name().to_owned(),
            branch: preview.branch,
            state: preview.state,
        })
    }
    pub fn repositories(&self) -> Result<Vec<RepositorySummary>, CodeEnvironmentUseCaseError> {
        self.store
            .repositories()
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .into_iter()
            .map(|repository| self.repository_summary(repository))
            .collect()
    }
    pub fn create_work(
        &self,
        title: &str,
        objective: &str,
        work_type: WorkType,
        project_ids: Vec<LocalId>,
    ) -> Result<WorkSummary, CodeEnvironmentUseCaseError> {
        if project_ids.is_empty() {
            return Err(CodeEnvironmentUseCaseError::Domain(
                crate::domain::WorkspaceDomainError::InvalidText("work projects"),
            ));
        }
        for project_id in &project_ids {
            self.repository_by_id(project_id)?;
        }
        let work = WorkItem::create(
            LocalId::generate("work"),
            title.trim().to_owned(),
            objective.trim().to_owned(),
            work_type,
            now(),
        )
        .map_err(CodeEnvironmentUseCaseError::Domain)?;
        self.store.save_work(&work, &project_ids).map_err(CodeEnvironmentUseCaseError::Store)?;
        Ok(work_summary(work, project_ids))
    }
    pub fn works(&self) -> Result<Vec<WorkSummary>, CodeEnvironmentUseCaseError> {
        self.store
            .works()
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .into_iter()
            .map(|work| {
                let project_ids = self
                    .store
                    .projects_for_work(work.id())
                    .map_err(CodeEnvironmentUseCaseError::Store)?;
                Ok(work_summary(work, project_ids))
            })
            .collect()
    }
    pub fn work_by_id(
        &self,
        work_id: &LocalId,
    ) -> Result<WorkSummary, CodeEnvironmentUseCaseError> {
        let work = self
            .store
            .work_by_id(work_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::WorkMissing)?;
        let project_ids =
            self.store.projects_for_work(work_id).map_err(CodeEnvironmentUseCaseError::Store)?;
        Ok(work_summary(work, project_ids))
    }
    pub fn bind_work_conversation(
        &self,
        conversation_id: &LocalId,
        work_id: &LocalId,
    ) -> Result<(), CodeEnvironmentUseCaseError> {
        self.work_by_id(work_id)?;
        self.store
            .bind_work_conversation(conversation_id, work_id, now())
            .map_err(CodeEnvironmentUseCaseError::Store)
    }
    pub fn work_conversation(
        &self,
        work_id: &LocalId,
    ) -> Result<Option<LocalId>, CodeEnvironmentUseCaseError> {
        self.store.work_conversation(work_id).map_err(CodeEnvironmentUseCaseError::Store)
    }
    pub fn conversation_work(
        &self,
        conversation_id: &LocalId,
    ) -> Result<LocalId, CodeEnvironmentUseCaseError> {
        self.store
            .conversation_work(conversation_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::WorkMissing)
    }
    pub fn repository_by_id(
        &self,
        repository_id: &LocalId,
    ) -> Result<RepositorySummary, CodeEnvironmentUseCaseError> {
        let repository = self
            .store
            .repository_by_id(repository_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        self.repository_summary(repository)
    }
    pub fn repository_working_directory(
        &self,
        repository_id: &LocalId,
    ) -> Result<PathBuf, CodeEnvironmentUseCaseError> {
        let repository = self
            .store
            .repository_by_id(repository_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        let path = PathBuf::from(repository.root_path());
        if !path.is_dir() {
            return Err(CodeEnvironmentUseCaseError::RepositoryMissing);
        }
        Ok(path)
    }
    pub fn changes(
        &self,
        project_id: &LocalId,
    ) -> Result<Vec<CodeChangeSummary>, CodeEnvironmentUseCaseError> {
        self.repository_by_id(project_id)?;
        self.store
            .changes_for_project(project_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .into_iter()
            .map(|change| self.change_summary(change))
            .collect()
    }
    pub fn preview_code_change(
        &self,
        project_id: &LocalId,
        title: &str,
        requested_branch: &str,
    ) -> Result<CodeChangePreview, CodeEnvironmentUseCaseError> {
        let project = self
            .store
            .repository_by_id(project_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        let title = title.trim();
        if title.is_empty() {
            return Err(CodeEnvironmentUseCaseError::Domain(
                crate::domain::WorkspaceDomainError::InvalidText("work"),
            ));
        }
        let branch = if requested_branch.trim().is_empty() {
            format!("orbit/{}", safe_slug(title))
        } else {
            requested_branch.trim().to_owned()
        };
        let root = Path::new(project.root_path());
        if !self.git.branch_is_valid(root, &branch).map_err(CodeEnvironmentUseCaseError::Git)? {
            return Err(CodeEnvironmentUseCaseError::InvalidBranch);
        }
        if self.git.branch_exists(root, &branch).map_err(CodeEnvironmentUseCaseError::Git)? {
            return Err(CodeEnvironmentUseCaseError::BranchExists);
        }
        let change_id = LocalId::generate("change");
        let target = self.worktree_root.join(project.id().as_str()).join(change_id.as_str());
        if target.exists() {
            return Err(CodeEnvironmentUseCaseError::TargetExists);
        }
        let preview_id = LocalId::generate("change-preview").as_str().to_owned();
        let expires_at = now() + PREVIEW_TTL_MILLIS;
        self.change_previews.lock().map_err(|_| CodeEnvironmentUseCaseError::Unavailable)?.insert(
            preview_id.clone(),
            PendingCodeChangePreview {
                change_id,
                project: project.clone(),
                title: title.to_owned(),
                branch: branch.clone(),
                target,
                expires_at,
            },
        );
        Ok(CodeChangePreview {
            id: preview_id,
            project_id: project.id().as_str().to_owned(),
            project_name: project.name().to_owned(),
            title: title.to_owned(),
            branch,
            expires_at_epoch_millis: expires_at,
        })
    }
    pub fn confirm_code_change(
        &self,
        preview_id: &str,
    ) -> Result<CodeChangeSummary, CodeEnvironmentUseCaseError> {
        let preview = self
            .change_previews
            .lock()
            .map_err(|_| CodeEnvironmentUseCaseError::Unavailable)?
            .remove(preview_id)
            .ok_or(CodeEnvironmentUseCaseError::PreviewMissing)?;
        if now() > preview.expires_at {
            return Err(CodeEnvironmentUseCaseError::PreviewExpired);
        }
        if self
            .git
            .branch_exists(Path::new(preview.project.root_path()), &preview.branch)
            .map_err(CodeEnvironmentUseCaseError::Git)?
            || preview.target.exists()
        {
            return Err(CodeEnvironmentUseCaseError::TargetExists);
        }
        self.git
            .create_worktree(
                Path::new(preview.project.root_path()),
                &preview.target,
                &preview.branch,
            )
            .map_err(CodeEnvironmentUseCaseError::Git)?;
        let change = CodeChange::create(
            preview.change_id,
            preview.project.id().clone(),
            preview.title,
            preview.branch,
            preview.target.to_string_lossy().to_string(),
            now(),
        )
        .map_err(CodeEnvironmentUseCaseError::Domain)?;
        self.store.save_change(&change).map_err(CodeEnvironmentUseCaseError::Store)?;
        self.change_summary(change)
    }
    fn change_summary(
        &self,
        change: CodeChange,
    ) -> Result<CodeChangeSummary, CodeEnvironmentUseCaseError> {
        let state = self
            .git
            .inspect(Path::new(change.worktree_path()))
            .map_or(WorktreeState::Missing, |value| value.state);
        Ok(CodeChangeSummary {
            id: change.id().as_str().to_owned(),
            project_id: change.project_id().as_str().to_owned(),
            title: change.title().to_owned(),
            branch: change.branch().to_owned(),
            state,
        })
    }
    pub fn worktree_context_by_id(
        &self,
        id: &LocalId,
    ) -> Result<WorktreeContextSummary, CodeEnvironmentUseCaseError> {
        if let Some(change) =
            self.store.change_by_id(id).map_err(CodeEnvironmentUseCaseError::Store)?
        {
            let project = self
                .store
                .repository_by_id(change.project_id())
                .map_err(CodeEnvironmentUseCaseError::Store)?
                .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
            let state = self
                .git
                .inspect(Path::new(change.worktree_path()))
                .map_or(WorktreeState::Missing, |value| value.state);
            return Ok(WorktreeContextSummary {
                id: change.id().as_str().to_owned(),
                project_name: project.name().to_owned(),
                branch: change.branch().to_owned(),
                state,
            });
        }
        let legacy = self.worktree_by_id(id)?;
        Ok(WorktreeContextSummary {
            id: legacy.id,
            project_name: legacy.repository_name,
            branch: legacy.branch,
            state: legacy.state,
        })
    }
    pub fn worktree_by_id(
        &self,
        environment_id: &LocalId,
    ) -> Result<EnvironmentSummary, CodeEnvironmentUseCaseError> {
        let environment = self
            .store
            .environment_by_id(environment_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::EnvironmentMissing)?;
        let repository = self
            .store
            .repository_by_id(environment.repository_id())
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        let state = self
            .git
            .inspect(Path::new(environment.worktree_path()))
            .map_or(WorktreeState::Missing, |value| value.state);
        Ok(EnvironmentSummary {
            id: environment.id().as_str().to_owned(),
            initiative_id: environment.initiative_id().as_str().to_owned(),
            repository_name: repository.name().to_owned(),
            branch: environment.branch().to_owned(),
            state,
        })
    }
    pub fn worktree_working_directory(
        &self,
        environment_id: &LocalId,
    ) -> Result<PathBuf, CodeEnvironmentUseCaseError> {
        let path = if let Some(change) =
            self.store.change_by_id(environment_id).map_err(CodeEnvironmentUseCaseError::Store)?
        {
            PathBuf::from(change.worktree_path())
        } else {
            let environment = self
                .store
                .environment_by_id(environment_id)
                .map_err(CodeEnvironmentUseCaseError::Store)?
                .ok_or(CodeEnvironmentUseCaseError::EnvironmentMissing)?;
            PathBuf::from(environment.worktree_path())
        };
        if !path.is_dir() {
            return Err(CodeEnvironmentUseCaseError::EnvironmentMissing);
        }
        Ok(path)
    }
    pub fn bind_worktree_conversation(
        &self,
        conversation_id: &LocalId,
        environment_id: &LocalId,
    ) -> Result<(), CodeEnvironmentUseCaseError> {
        self.worktree_context_by_id(environment_id)?;
        self.store
            .bind_conversation(conversation_id, "worktree", environment_id, now())
            .map_err(CodeEnvironmentUseCaseError::Store)
    }
    pub fn worktree_conversation(
        &self,
        environment_id: &LocalId,
    ) -> Result<Option<LocalId>, CodeEnvironmentUseCaseError> {
        self.store
            .bound_conversation("worktree", environment_id)
            .map_err(CodeEnvironmentUseCaseError::Store)
    }
    pub fn conversation_worktree(
        &self,
        conversation_id: &LocalId,
    ) -> Result<LocalId, CodeEnvironmentUseCaseError> {
        self.store
            .conversation_target(conversation_id, "worktree")
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::EnvironmentMissing)
    }
    pub fn bind_repository_conversation(
        &self,
        conversation_id: &LocalId,
        repository_id: &LocalId,
    ) -> Result<(), CodeEnvironmentUseCaseError> {
        self.repository_by_id(repository_id)?;
        self.store
            .bind_conversation(conversation_id, "repository", repository_id, now())
            .map_err(CodeEnvironmentUseCaseError::Store)
    }
    pub fn repository_conversation(
        &self,
        repository_id: &LocalId,
    ) -> Result<Option<LocalId>, CodeEnvironmentUseCaseError> {
        self.store
            .bound_conversation("repository", repository_id)
            .map_err(CodeEnvironmentUseCaseError::Store)
    }
    pub fn conversation_repository(
        &self,
        conversation_id: &LocalId,
    ) -> Result<LocalId, CodeEnvironmentUseCaseError> {
        self.store
            .conversation_target(conversation_id, "repository")
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)
    }
    fn repository_summary(
        &self,
        repository: CodeRepository,
    ) -> Result<RepositorySummary, CodeEnvironmentUseCaseError> {
        let inspection = self
            .git
            .inspect(Path::new(repository.root_path()))
            .map_err(CodeEnvironmentUseCaseError::Git)?;
        Ok(RepositorySummary {
            id: repository.id().as_str().to_owned(),
            name: repository.name().to_owned(),
            branch: inspection.branch,
            state: inspection.state,
        })
    }
    pub fn repository(
        &self,
        project_id: &LocalId,
    ) -> Result<Option<RepositorySummary>, CodeEnvironmentUseCaseError> {
        let Some(repository) = self
            .store
            .repository_for_project(project_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
        else {
            return Ok(None);
        };
        let inspection = self
            .git
            .inspect(Path::new(repository.root_path()))
            .map_err(CodeEnvironmentUseCaseError::Git)?;
        Ok(Some(RepositorySummary {
            id: repository.id().as_str().to_owned(),
            name: repository.name().to_owned(),
            branch: inspection.branch,
            state: inspection.state,
        }))
    }
    pub fn environment(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<EnvironmentSummary>, CodeEnvironmentUseCaseError> {
        let Some(environment) = self
            .store
            .active_environment(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
        else {
            return Ok(None);
        };
        let repository = self
            .store
            .repository_for_initiative(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        let state = match self.git.inspect(Path::new(environment.worktree_path())) {
            Ok(info) => info.state,
            Err(_) => WorktreeState::Missing,
        };
        Ok(Some(EnvironmentSummary {
            id: environment.id().as_str().to_owned(),
            initiative_id: initiative_id.as_str().to_owned(),
            repository_name: repository.name().to_owned(),
            branch: environment.branch().to_owned(),
            state,
        }))
    }

    /// Native-only lookup. The WebView never receives this filesystem path.
    pub fn working_directory(
        &self,
        initiative_id: &LocalId,
    ) -> Result<PathBuf, CodeEnvironmentUseCaseError> {
        let environment = self
            .store
            .active_environment(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::EnvironmentMissing)?;
        let path = PathBuf::from(environment.worktree_path());
        if !path.is_dir() {
            return Err(CodeEnvironmentUseCaseError::EnvironmentMissing);
        }
        Ok(path)
    }

    #[must_use]
    pub fn worktree_root(&self) -> &Path {
        &self.worktree_root
    }
    pub fn preview_create(
        &self,
        initiative_id: &LocalId,
    ) -> Result<ChangePreview, CodeEnvironmentUseCaseError> {
        if self
            .store
            .active_environment(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .is_some()
        {
            return Err(CodeEnvironmentUseCaseError::EnvironmentExists);
        }
        let repository = self
            .store
            .repository_for_initiative(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        let inspection = self
            .git
            .inspect(Path::new(repository.root_path()))
            .map_err(CodeEnvironmentUseCaseError::Git)?;
        let branch = format!("orbit/{}", safe_slug(initiative_id.as_str()));
        if self
            .git
            .branch_exists(&inspection.root, &branch)
            .map_err(CodeEnvironmentUseCaseError::Git)?
        {
            return Err(CodeEnvironmentUseCaseError::BranchExists);
        }
        let target = self.worktree_root.join(repository.id().as_str()).join(initiative_id.as_str());
        if target.exists() {
            return Err(CodeEnvironmentUseCaseError::TargetExists);
        }
        self.save_preview(
            PreviewKind::Create,
            initiative_id,
            repository,
            branch,
            target,
            inspection.state,
        )
    }
    pub fn preview_remove(
        &self,
        initiative_id: &LocalId,
    ) -> Result<ChangePreview, CodeEnvironmentUseCaseError> {
        let environment = self
            .store
            .active_environment(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::EnvironmentMissing)?;
        let repository = self
            .store
            .repository_for_initiative(initiative_id)
            .map_err(CodeEnvironmentUseCaseError::Store)?
            .ok_or(CodeEnvironmentUseCaseError::RepositoryMissing)?;
        let state = match self.git.inspect(Path::new(environment.worktree_path())) {
            Ok(info) => info.state,
            Err(_) => WorktreeState::Missing,
        };
        if state != WorktreeState::Clean {
            return Err(CodeEnvironmentUseCaseError::RemovalBlocked);
        }
        self.save_preview(
            PreviewKind::Remove,
            initiative_id,
            repository,
            environment.branch().to_owned(),
            PathBuf::from(environment.worktree_path()),
            state,
        )
    }
    pub fn confirm_preview(
        &self,
        preview_id: &str,
    ) -> Result<Option<EnvironmentSummary>, CodeEnvironmentUseCaseError> {
        let preview = self
            .previews
            .lock()
            .map_err(|_| CodeEnvironmentUseCaseError::Unavailable)?
            .remove(preview_id)
            .ok_or(CodeEnvironmentUseCaseError::PreviewMissing)?;
        if now() > preview.expires_at {
            return Err(CodeEnvironmentUseCaseError::PreviewExpired);
        }
        match preview.kind {
            PreviewKind::Create => {
                self.git
                    .create_worktree(
                        Path::new(preview.repository.root_path()),
                        &preview.target,
                        &preview.branch,
                    )
                    .map_err(CodeEnvironmentUseCaseError::Git)?;
                let value = CodeEnvironment::create(
                    LocalId::generate("environment"),
                    preview.initiative_id.clone(),
                    preview.repository.id().clone(),
                    preview.branch,
                    preview.target.to_string_lossy().to_string(),
                    now(),
                )
                .map_err(CodeEnvironmentUseCaseError::Domain)?;
                self.store.save_environment(&value).map_err(CodeEnvironmentUseCaseError::Store)?;
                self.environment(&preview.initiative_id)
            }
            PreviewKind::Remove => {
                let state = self
                    .git
                    .inspect(&preview.target)
                    .map(|info| info.state)
                    .unwrap_or(WorktreeState::Missing);
                if state != WorktreeState::Clean {
                    return Err(CodeEnvironmentUseCaseError::RemovalBlocked);
                }
                self.git
                    .remove_worktree(Path::new(preview.repository.root_path()), &preview.target)
                    .map_err(CodeEnvironmentUseCaseError::Git)?;
                let environment = self
                    .store
                    .active_environment(&preview.initiative_id)
                    .map_err(CodeEnvironmentUseCaseError::Store)?
                    .ok_or(CodeEnvironmentUseCaseError::EnvironmentMissing)?
                    .mark_removed();
                self.store
                    .save_environment(&environment)
                    .map_err(CodeEnvironmentUseCaseError::Store)?;
                Ok(None)
            }
        }
    }
    fn save_preview(
        &self,
        kind: PreviewKind,
        initiative_id: &LocalId,
        repository: CodeRepository,
        branch: String,
        target: PathBuf,
        state: WorktreeState,
    ) -> Result<ChangePreview, CodeEnvironmentUseCaseError> {
        let id = LocalId::generate("git-preview").as_str().to_owned();
        let expires = now() + PREVIEW_TTL_MILLIS;
        self.previews.lock().map_err(|_| CodeEnvironmentUseCaseError::Unavailable)?.insert(
            id.clone(),
            PendingPreview {
                kind,
                initiative_id: initiative_id.clone(),
                repository: repository.clone(),
                branch: branch.clone(),
                target,
                expires_at: expires,
            },
        );
        Ok(ChangePreview {
            id,
            action: if kind == PreviewKind::Create { "create" } else { "remove" },
            branch,
            repository_name: repository.name().to_owned(),
            expires_at_epoch_millis: expires,
            state,
        })
    }
}
fn safe_slug(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect()
}
fn work_summary(work: WorkItem, project_ids: Vec<LocalId>) -> WorkSummary {
    WorkSummary {
        id: work.id().as_str().to_owned(),
        title: work.title().to_owned(),
        objective: work.objective().to_owned(),
        work_type: work.work_type(),
        status: work.status(),
        project_ids: project_ids.into_iter().map(|id| id.as_str().to_owned()).collect(),
        updated_at_epoch_millis: work.updated_at_epoch_millis(),
    }
}
fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |value| value.as_millis() as i64)
}
#[derive(Debug)]
pub enum CodeEnvironmentUseCaseError {
    Domain(crate::domain::WorkspaceDomainError),
    Store(CodeEnvironmentStoreError),
    Git(GitCliError),
    RepositoryMissing,
    WorkMissing,
    EnvironmentMissing,
    EnvironmentExists,
    BranchExists,
    TargetExists,
    PreviewMissing,
    PreviewExpired,
    RemovalBlocked,
    InvalidBranch,
    Unavailable,
}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        path::Path,
        process::Command,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::CodeEnvironmentService;
    use crate::{
        application::WorkspaceService,
        domain::WorkType,
        infrastructure::{SqliteCodeEnvironmentStore, SqliteWorkspaceStore},
    };

    #[test]
    fn persists_two_isolated_worktrees_for_distinct_initiatives() {
        let base = env::temp_dir().join(format!(
            "orbit-environment-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos()
        ));
        let repository = base.join("repository");
        let database = base.join("orbit.sqlite3");
        let worktree_root = base.join("worktrees");
        fs::create_dir_all(&repository).expect("temporary repository");
        git(&repository, ["init"]);
        git(&repository, ["config", "user.email", "orbit@example.test"]);
        git(&repository, ["config", "user.name", "Orbit test"]);
        git(&repository, ["commit", "--allow-empty", "-m", "initial"]);

        let workspace =
            WorkspaceService::new(SqliteWorkspaceStore::open(&database).expect("workspace"));
        let project = workspace.create_project("Orbit").expect("project");
        let first = workspace
            .create_initiative(project.id(), "Primeira", "Isolar a primeira frente")
            .expect("first initiative");
        let second = workspace
            .create_initiative(project.id(), "Segunda", "Isolar a segunda frente")
            .expect("second initiative");
        let service = CodeEnvironmentService::new(
            SqliteCodeEnvironmentStore::open(&database).expect("environment store"),
            worktree_root,
        );
        service.connect_repository(project.id(), &repository).expect("connect repository");

        let first_preview = service.preview_create(first.id()).expect("first preview");
        let first_environment = service
            .confirm_preview(&first_preview.id)
            .expect("first confirmation")
            .expect("first environment");
        let second_preview = service.preview_create(second.id()).expect("second preview");
        let second_environment = service
            .confirm_preview(&second_preview.id)
            .expect("second confirmation")
            .expect("second environment");

        assert_ne!(first_environment.branch, second_environment.branch);
        assert!(service.environment(first.id()).expect("reload first").is_some());
        assert!(service.environment(second.id()).expect("reload second").is_some());

        let first_remove = service.preview_remove(first.id()).expect("first remove preview");
        service.confirm_preview(&first_remove.id).expect("remove first");
        let second_remove = service.preview_remove(second.id()).expect("second remove preview");
        service.confirm_preview(&second_remove.id).expect("remove second");
        drop(service);
        drop(workspace);
        fs::remove_dir_all(&base).expect("remove temporary test data");
    }

    #[test]
    fn imports_multiple_repositories_and_reuses_one_root_across_projects() {
        let base = env::temp_dir().join(format!(
            "orbit-import-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos()
        ));
        let first_repository = base.join("first");
        let second_repository = base.join("second");
        let database = base.join("orbit.sqlite3");
        for repository in [&first_repository, &second_repository] {
            fs::create_dir_all(repository).expect("temporary repository");
            git(repository, ["init"]);
            git(repository, ["config", "user.email", "orbit@example.test"]);
            git(repository, ["config", "user.name", "Orbit test"]);
            git(repository, ["commit", "--allow-empty", "-m", "initial"]);
        }

        let workspace =
            WorkspaceService::new(SqliteWorkspaceStore::open(&database).expect("workspace"));
        let product = workspace.create_project("Produto").expect("first project");
        let service = CodeEnvironmentService::new(
            SqliteCodeEnvironmentStore::open(&database).expect("environment store"),
            base.join("worktrees"),
        );

        let imported =
            service.connect_repository(product.id(), &first_repository).expect("first import");
        service.connect_repository(product.id(), &second_repository).expect("second import");
        assert_eq!(service.repositories().expect("product repositories").len(), 2);

        let duplicate =
            service.preview_repository_import(&first_repository).expect("duplicate preview");
        assert!(duplicate.already_imported);
        let associated = service
            .confirm_repository_import(&duplicate.id)
            .expect("associate existing repository");
        assert_eq!(associated.id, imported.id);
        assert_eq!(service.repositories().expect("all projects").len(), 2);

        drop(service);
        drop(workspace);
        fs::remove_dir_all(&base).expect("remove temporary test data");
    }

    #[test]
    fn project_supports_direct_worktree_and_multi_project_work_without_legacy_project() {
        let base = env::temp_dir().join(format!(
            "orbit-project-work-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos()
        ));
        let first_repository = base.join("first");
        let second_repository = base.join("second");
        let database = base.join("orbit.sqlite3");
        for repository in [&first_repository, &second_repository] {
            fs::create_dir_all(repository).expect("temporary repository");
            git(repository, ["init"]);
            git(repository, ["config", "user.email", "orbit@example.test"]);
            git(repository, ["config", "user.name", "Orbit test"]);
            git(repository, ["commit", "--allow-empty", "-m", "initial"]);
        }
        let service = CodeEnvironmentService::new(
            SqliteCodeEnvironmentStore::open(&database).expect("environment store"),
            base.join("worktrees"),
        );
        let first_preview = service.preview_repository_import(&first_repository).expect("preview");
        let first = service.confirm_repository_import(&first_preview.id).expect("first project");
        let second_preview =
            service.preview_repository_import(&second_repository).expect("preview");
        let second = service.confirm_repository_import(&second_preview.id).expect("second project");
        let first_id = crate::domain::LocalId::new(first.id).expect("project id");
        let second_id = crate::domain::LocalId::new(second.id).expect("project id");
        let change_preview = service
            .preview_code_change(&first_id, "Fix authentication", "")
            .expect("worktree preview");
        let change = service.confirm_code_change(&change_preview.id).expect("worktree");
        let change_id = crate::domain::LocalId::new(change.id).expect("change id");
        assert!(service
            .worktree_working_directory(&change_id)
            .expect("working directory")
            .is_dir());
        let work = service
            .create_work(
                "Shared authentication",
                "Keep both clients compatible",
                WorkType::Feature,
                vec![first_id.clone(), second_id],
            )
            .expect("work");
        assert_eq!(work.project_ids.len(), 2);
        let second_change_preview = service
            .preview_code_change(&first_id, "Fix logout", "")
            .expect("second worktree preview");
        service.confirm_code_change(&second_change_preview.id).expect("second worktree");
        assert_eq!(service.changes(&first_id).expect("changes").len(), 2);
        drop(service);

        let reopened = CodeEnvironmentService::new(
            SqliteCodeEnvironmentStore::open(&database).expect("reopened store"),
            base.join("worktrees"),
        );
        assert_eq!(reopened.repositories().expect("reopened projects").len(), 2);
        assert_eq!(reopened.works().expect("reopened works").len(), 1);
        assert_eq!(reopened.changes(&first_id).expect("reopened changes").len(), 2);
        drop(reopened);
        fs::remove_dir_all(&base).expect("remove temporary test data");
    }

    fn git<const N: usize>(repository: &Path, args: [&str; N]) {
        let status =
            Command::new("git").current_dir(repository).args(args).status().expect("Git installed");
        assert!(status.success());
    }
}
