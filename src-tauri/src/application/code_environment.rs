use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    domain::{CodeEnvironment, CodeRepository, LocalId, WorktreeState},
    infrastructure::{CodeEnvironmentStoreError, GitCli, GitCliError, SqliteCodeEnvironmentStore},
};

const PREVIEW_TTL_MILLIS: i64 = 5 * 60 * 1000;

/// Rust-owned use cases for Git environments. It is the sole caller of Git.
pub struct CodeEnvironmentService {
    store: SqliteCodeEnvironmentStore,
    git: GitCli,
    worktree_root: PathBuf,
    previews: Mutex<HashMap<String, PendingPreview>>,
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
pub struct EnvironmentSummary {
    pub id: String,
    pub initiative_id: String,
    pub repository_name: String,
    pub branch: String,
    pub state: WorktreeState,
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
        Self { store, git: GitCli, worktree_root, previews: Mutex::new(HashMap::new()) }
    }
    pub fn connect_repository(
        &self,
        project_id: &LocalId,
        candidate: &Path,
    ) -> Result<RepositorySummary, CodeEnvironmentUseCaseError> {
        let inspection = self.git.inspect(candidate).map_err(CodeEnvironmentUseCaseError::Git)?;
        let repository = CodeRepository::create(
            LocalId::generate("repository"),
            project_id.clone(),
            inspection.name.clone(),
            inspection.root.to_string_lossy().to_string(),
        )
        .map_err(CodeEnvironmentUseCaseError::Domain)?;
        self.store.save_repository(&repository).map_err(CodeEnvironmentUseCaseError::Store)?;
        Ok(RepositorySummary {
            id: repository.id().as_str().to_owned(),
            name: inspection.name,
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
fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |value| value.as_millis() as i64)
}
#[derive(Debug)]
pub enum CodeEnvironmentUseCaseError {
    Domain(crate::domain::WorkspaceDomainError),
    Store(CodeEnvironmentStoreError),
    Git(GitCliError),
    RepositoryMissing,
    EnvironmentMissing,
    EnvironmentExists,
    BranchExists,
    TargetExists,
    PreviewMissing,
    PreviewExpired,
    RemovalBlocked,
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

    fn git<const N: usize>(repository: &Path, args: [&str; N]) {
        let status =
            Command::new("git").current_dir(repository).args(args).status().expect("Git installed");
        assert!(status.success());
    }
}
