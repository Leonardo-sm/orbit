use crate::domain::{
    CodeChange, CodeEnvironment, CodeEnvironmentStatus, CodeRepository, LocalId, WorkItem,
    WorkStatus, WorkType,
};
use rusqlite::{params, Connection};
use std::{path::Path, sync::Mutex};

pub struct SqliteCodeEnvironmentStore {
    connection: Mutex<Connection>,
}
impl SqliteCodeEnvironmentStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CodeEnvironmentStoreError> {
        let connection = Connection::open(path)?;
        connection.execute_batch("PRAGMA foreign_keys = ON;
          CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY);
          CREATE TABLE IF NOT EXISTS code_repositories (id TEXT PRIMARY KEY, project_id TEXT NOT NULL REFERENCES projects(id), name TEXT NOT NULL, root_path TEXT NOT NULL UNIQUE);
          CREATE TABLE IF NOT EXISTS code_projects (id TEXT PRIMARY KEY, name TEXT NOT NULL, root_path TEXT NOT NULL UNIQUE);
          CREATE TABLE IF NOT EXISTS code_changes (id TEXT PRIMARY KEY, project_id TEXT NOT NULL REFERENCES code_projects(id), work_id TEXT, title TEXT NOT NULL, branch TEXT NOT NULL, worktree_path TEXT NOT NULL UNIQUE, status TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL);
          CREATE TABLE IF NOT EXISTS work_items (id TEXT PRIMARY KEY, title TEXT NOT NULL, objective TEXT NOT NULL, work_type TEXT NOT NULL CHECK(work_type IN ('feature','bug','refactor','chore')), status TEXT NOT NULL CHECK(status IN ('active','completed','archived')), created_at_epoch_millis INTEGER NOT NULL, updated_at_epoch_millis INTEGER NOT NULL);
          CREATE TABLE IF NOT EXISTS work_projects (work_id TEXT NOT NULL REFERENCES work_items(id) ON DELETE CASCADE, project_id TEXT NOT NULL REFERENCES code_projects(id), created_at_epoch_millis INTEGER NOT NULL, PRIMARY KEY(work_id, project_id));
          CREATE TABLE IF NOT EXISTS work_conversation_bindings (conversation_id TEXT PRIMARY KEY REFERENCES conversations(id) ON DELETE CASCADE, work_id TEXT NOT NULL UNIQUE REFERENCES work_items(id) ON DELETE CASCADE, created_at_epoch_millis INTEGER NOT NULL);
          CREATE UNIQUE INDEX IF NOT EXISTS active_change_branch_idx ON code_changes(project_id, branch) WHERE status = 'active';
          INSERT OR IGNORE INTO code_projects(id, name, root_path) SELECT id, name, root_path FROM code_repositories;
          DROP INDEX IF EXISTS code_repositories_project_idx;
          CREATE INDEX IF NOT EXISTS code_repositories_project_idx ON code_repositories(project_id);
          CREATE TABLE IF NOT EXISTS project_repositories (project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE, repository_id TEXT NOT NULL REFERENCES code_repositories(id) ON DELETE CASCADE, created_at_epoch_millis INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(project_id, repository_id));
          CREATE TABLE IF NOT EXISTS code_environments (id TEXT PRIMARY KEY, initiative_id TEXT NOT NULL REFERENCES initiatives(id), repository_id TEXT NOT NULL REFERENCES code_repositories(id), branch TEXT NOT NULL, worktree_path TEXT NOT NULL UNIQUE, status TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL);
          CREATE UNIQUE INDEX IF NOT EXISTS active_environment_per_initiative ON code_environments(initiative_id) WHERE status = 'active';
          CREATE TABLE IF NOT EXISTS code_conversation_bindings (conversation_id TEXT PRIMARY KEY REFERENCES conversations(id) ON DELETE CASCADE, scope TEXT NOT NULL CHECK(scope IN ('repository','worktree','initiative')), target_id TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL, UNIQUE(scope,target_id));
          INSERT OR IGNORE INTO schema_migrations(version) VALUES (4);")?;
        let has_projects: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='projects')",
            [],
            |row| row.get(0),
        )?;
        if has_projects {
            connection.execute("INSERT OR IGNORE INTO project_repositories(project_id, repository_id, created_at_epoch_millis) SELECT project_id, id, 0 FROM code_repositories", [])?;
        }
        Ok(Self { connection: Mutex::new(connection) })
    }
    pub fn save_repository(&self, value: &CodeRepository) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute("INSERT INTO code_projects(id, name, root_path) VALUES(?1,?2,?3) ON CONFLICT(root_path) DO UPDATE SET name=excluded.name", params![value.id().as_str(),value.name(),value.root_path()])?;
        Ok(())
    }
    pub fn repositories(&self) -> Result<Vec<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, name, root_path FROM code_projects ORDER BY name COLLATE NOCASE, id",
        )?;
        let values = statement
            .query_map([], repository_row)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(CodeEnvironmentStoreError::from)?;
        Ok(values)
    }
    pub fn save_legacy_repository(
        &self,
        project_id: &LocalId,
        value: &CodeRepository,
    ) -> Result<(), CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        connection.execute("INSERT INTO code_repositories(id, project_id, name, root_path) VALUES(?1,?2,?3,?4) ON CONFLICT(root_path) DO UPDATE SET name=excluded.name", params![value.id().as_str(), project_id.as_str(), value.name(), value.root_path()])?;
        connection.execute("INSERT OR IGNORE INTO project_repositories(project_id, repository_id, created_at_epoch_millis) SELECT ?1, id, 0 FROM code_repositories WHERE root_path=?2", params![project_id.as_str(), value.root_path()])?;
        Ok(())
    }
    pub fn repositories_for_project(
        &self,
        project_id: &LocalId,
    ) -> Result<Vec<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT cp.id, cp.name, cp.root_path FROM code_projects cp JOIN project_repositories pr ON pr.repository_id=cp.id WHERE pr.project_id=?1 ORDER BY cp.name COLLATE NOCASE, cp.id",
        )?;
        let values = statement
            .query_map(params![project_id.as_str()], repository_row)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(Into::into);
        values
    }
    pub fn repository_by_id(
        &self,
        repository_id: &LocalId,
    ) -> Result<Option<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement =
            connection.prepare("SELECT id, name, root_path FROM code_projects WHERE id=?1")?;
        let mut rows = statement.query(params![repository_id.as_str()])?;
        Ok(rows.next()?.map(repository_row).transpose()?)
    }
    pub fn repository_by_root(
        &self,
        root_path: &str,
    ) -> Result<Option<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare("SELECT id, name, root_path FROM code_projects WHERE root_path=?1")?;
        let mut rows = statement.query(params![root_path])?;
        Ok(rows.next()?.map(repository_row).transpose()?)
    }
    pub fn associate_repository(
        &self,
        project_id: &LocalId,
        repository_id: &LocalId,
    ) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute(
            "INSERT OR IGNORE INTO project_repositories(project_id, repository_id, created_at_epoch_millis) VALUES(?1,?2,0)",
            params![project_id.as_str(), repository_id.as_str()],
        )?;
        Ok(())
    }
    pub fn bind_conversation(
        &self,
        conversation_id: &LocalId,
        scope: &str,
        target_id: &LocalId,
        now: i64,
    ) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute(
            "INSERT INTO code_conversation_bindings(conversation_id,scope,target_id,created_at_epoch_millis) VALUES(?1,?2,?3,?4) ON CONFLICT(scope,target_id) DO NOTHING",
            params![conversation_id.as_str(), scope, target_id.as_str(), now],
        )?;
        Ok(())
    }
    pub fn bound_conversation(
        &self,
        scope: &str,
        target_id: &LocalId,
    ) -> Result<Option<LocalId>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT conversation_id FROM code_conversation_bindings WHERE scope=?1 AND target_id=?2",
        )?;
        let mut rows = statement.query(params![scope, target_id.as_str()])?;
        Ok(rows.next()?.map(|row| local_id(row.get(0)?)).transpose()?)
    }
    pub fn conversation_target(
        &self,
        conversation_id: &LocalId,
        scope: &str,
    ) -> Result<Option<LocalId>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT target_id FROM code_conversation_bindings WHERE conversation_id=?1 AND scope=?2",
        )?;
        let mut rows = statement.query(params![conversation_id.as_str(), scope])?;
        Ok(rows.next()?.map(|row| local_id(row.get(0)?)).transpose()?)
    }
    pub fn repository_for_project(
        &self,
        project_id: &LocalId,
    ) -> Result<Option<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT cp.id, cp.name, cp.root_path FROM code_projects cp JOIN project_repositories pr ON pr.repository_id=cp.id WHERE pr.project_id=?1 ORDER BY cp.name COLLATE NOCASE, cp.id LIMIT 1",
        )?;
        let mut rows = statement.query(params![project_id.as_str()])?;
        Ok(rows.next()?.map(repository_row).transpose()?)
    }
    pub fn repository_for_initiative(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement=connection.prepare("SELECT cp.id,cp.name,cp.root_path FROM code_projects cp JOIN project_repositories pr ON pr.repository_id=cp.id JOIN initiatives i ON i.project_id=pr.project_id WHERE i.id=?1 ORDER BY cp.name COLLATE NOCASE, cp.id LIMIT 1")?;
        let mut rows = statement.query(params![initiative_id.as_str()])?;
        Ok(rows.next()?.map(repository_row).transpose()?)
    }
    pub fn save_change(&self, value: &CodeChange) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute("INSERT INTO code_changes(id,project_id,title,branch,worktree_path,status,created_at_epoch_millis) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(id) DO UPDATE SET status=excluded.status", params![value.id().as_str(),value.project_id().as_str(),value.title(),value.branch(),value.worktree_path(),status(value.status()),value.created_at_epoch_millis()])?;
        Ok(())
    }
    pub fn changes_for_project(
        &self,
        project_id: &LocalId,
    ) -> Result<Vec<CodeChange>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id,project_id,title,branch,worktree_path,status,created_at_epoch_millis FROM code_changes WHERE project_id=?1 AND status='active' ORDER BY created_at_epoch_millis DESC")?;
        let values = statement
            .query_map(params![project_id.as_str()], change_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(values)
    }
    pub fn change_by_id(
        &self,
        change_id: &LocalId,
    ) -> Result<Option<CodeChange>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id,project_id,title,branch,worktree_path,status,created_at_epoch_millis FROM code_changes WHERE id=?1 AND status='active'")?;
        let mut rows = statement.query(params![change_id.as_str()])?;
        Ok(rows.next()?.map(change_row).transpose()?)
    }
    pub fn save_work(
        &self,
        value: &WorkItem,
        project_ids: &[LocalId],
    ) -> Result<(), CodeEnvironmentStoreError> {
        let mut connection = self.connection()?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO work_items(id,title,objective,work_type,status,created_at_epoch_millis,updated_at_epoch_millis) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![value.id().as_str(), value.title(), value.objective(), work_type(value.work_type()), work_status(value.status()), value.created_at_epoch_millis(), value.updated_at_epoch_millis()],
        )?;
        for project_id in project_ids {
            transaction.execute(
                "INSERT INTO work_projects(work_id,project_id,created_at_epoch_millis) VALUES(?1,?2,?3)",
                params![value.id().as_str(), project_id.as_str(), value.created_at_epoch_millis()],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }
    pub fn works(&self) -> Result<Vec<WorkItem>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id,title,objective,work_type,status,created_at_epoch_millis,updated_at_epoch_millis FROM work_items WHERE status != 'archived' ORDER BY updated_at_epoch_millis DESC")?;
        let values = statement.query_map([], work_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(values)
    }
    pub fn projects_for_work(
        &self,
        work_id: &LocalId,
    ) -> Result<Vec<LocalId>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT project_id FROM work_projects WHERE work_id=?1 ORDER BY created_at_epoch_millis, project_id")?;
        let values = statement
            .query_map(params![work_id.as_str()], |row| local_id(row.get(0)?))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(values)
    }
    pub fn bind_work_conversation(
        &self,
        conversation_id: &LocalId,
        work_id: &LocalId,
        now: i64,
    ) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute(
            "INSERT INTO work_conversation_bindings(conversation_id,work_id,created_at_epoch_millis) VALUES(?1,?2,?3) ON CONFLICT(work_id) DO NOTHING",
            params![conversation_id.as_str(), work_id.as_str(), now],
        )?;
        Ok(())
    }
    pub fn work_conversation(
        &self,
        work_id: &LocalId,
    ) -> Result<Option<LocalId>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare("SELECT conversation_id FROM work_conversation_bindings WHERE work_id=?1")?;
        let mut rows = statement.query(params![work_id.as_str()])?;
        Ok(rows.next()?.map(|row| local_id(row.get(0)?)).transpose()?)
    }
    pub fn conversation_work(
        &self,
        conversation_id: &LocalId,
    ) -> Result<Option<LocalId>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection
            .prepare("SELECT work_id FROM work_conversation_bindings WHERE conversation_id=?1")?;
        let mut rows = statement.query(params![conversation_id.as_str()])?;
        Ok(rows.next()?.map(|row| local_id(row.get(0)?)).transpose()?)
    }
    pub fn work_by_id(
        &self,
        work_id: &LocalId,
    ) -> Result<Option<WorkItem>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id,title,objective,work_type,status,created_at_epoch_millis,updated_at_epoch_millis FROM work_items WHERE id=?1")?;
        let mut rows = statement.query(params![work_id.as_str()])?;
        Ok(rows.next()?.map(work_row).transpose()?)
    }
    pub fn save_environment(
        &self,
        value: &CodeEnvironment,
    ) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute("INSERT INTO code_environments(id,initiative_id,repository_id,branch,worktree_path,status,created_at_epoch_millis) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(id) DO UPDATE SET status=excluded.status",params![value.id().as_str(),value.initiative_id().as_str(),value.repository_id().as_str(),value.branch(),value.worktree_path(),status(value.status()),value.created_at_epoch_millis()])?;
        Ok(())
    }
    pub fn active_environment(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<CodeEnvironment>, CodeEnvironmentStoreError> {
        let c = self.connection()?;
        let mut s=c.prepare("SELECT id,initiative_id,repository_id,branch,worktree_path,status,created_at_epoch_millis FROM code_environments WHERE initiative_id=?1 AND status='active'")?;
        let mut r = s.query(params![initiative_id.as_str()])?;
        Ok(r.next()?.map(environment_row).transpose()?)
    }
    pub fn environment_by_id(
        &self,
        environment_id: &LocalId,
    ) -> Result<Option<CodeEnvironment>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id,initiative_id,repository_id,branch,worktree_path,status,created_at_epoch_millis FROM code_environments WHERE id=?1 AND status='active'")?;
        let mut rows = statement.query(params![environment_id.as_str()])?;
        Ok(rows.next()?.map(environment_row).transpose()?)
    }
    fn connection(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, Connection>, CodeEnvironmentStoreError> {
        self.connection.lock().map_err(|_| CodeEnvironmentStoreError::Lock)
    }
}
fn repository_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CodeRepository> {
    Ok(CodeRepository::restore(local_id(row.get(0)?)?, row.get(1)?, row.get(2)?))
}
fn change_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CodeChange> {
    let stored_status: String = row.get(5)?;
    Ok(CodeChange::restore(
        local_id(row.get(0)?)?,
        local_id(row.get(1)?)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        if stored_status == "active" {
            CodeEnvironmentStatus::Active
        } else {
            CodeEnvironmentStatus::Removed
        },
        row.get(6)?,
    ))
}
fn work_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorkItem> {
    let stored_type: String = row.get(3)?;
    let stored_status: String = row.get(4)?;
    let work_type = match stored_type.as_str() {
        "feature" => WorkType::Feature,
        "bug" => WorkType::Bug,
        "refactor" => WorkType::Refactor,
        "chore" => WorkType::Chore,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    let status = match stored_status.as_str() {
        "active" => WorkStatus::Active,
        "completed" => WorkStatus::Completed,
        "archived" => WorkStatus::Archived,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    Ok(WorkItem::restore(
        local_id(row.get(0)?)?,
        row.get(1)?,
        row.get(2)?,
        work_type,
        status,
        row.get(5)?,
        row.get(6)?,
    ))
}
fn environment_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CodeEnvironment> {
    let status: String = row.get(5)?;
    Ok(CodeEnvironment::restore(
        local_id(row.get(0)?)?,
        local_id(row.get(1)?)?,
        local_id(row.get(2)?)?,
        row.get(3)?,
        row.get(4)?,
        if status == "active" {
            CodeEnvironmentStatus::Active
        } else {
            CodeEnvironmentStatus::Removed
        },
        row.get(6)?,
    ))
}
fn local_id(value: String) -> rusqlite::Result<LocalId> {
    LocalId::new(value).map_err(|_| rusqlite::Error::InvalidQuery)
}
fn work_type(value: WorkType) -> &'static str {
    match value {
        WorkType::Feature => "feature",
        WorkType::Bug => "bug",
        WorkType::Refactor => "refactor",
        WorkType::Chore => "chore",
    }
}
fn work_status(value: WorkStatus) -> &'static str {
    match value {
        WorkStatus::Active => "active",
        WorkStatus::Completed => "completed",
        WorkStatus::Archived => "archived",
    }
}
fn status(value: CodeEnvironmentStatus) -> &'static str {
    match value {
        CodeEnvironmentStatus::Active => "active",
        CodeEnvironmentStatus::Removed => "removed",
    }
}
#[derive(Debug)]
pub enum CodeEnvironmentStoreError {
    Sql(rusqlite::Error),
    Lock,
}
impl From<rusqlite::Error> for CodeEnvironmentStoreError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sql(value)
    }
}
impl std::fmt::Display for CodeEnvironmentStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Não foi possível acessar os ambientes de código locais.")
    }
}
impl std::error::Error for CodeEnvironmentStoreError {}
