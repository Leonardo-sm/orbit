use crate::domain::{CodeEnvironment, CodeEnvironmentStatus, CodeRepository, LocalId};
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
          CREATE UNIQUE INDEX IF NOT EXISTS code_repositories_project_idx ON code_repositories(project_id);
          CREATE TABLE IF NOT EXISTS code_environments (id TEXT PRIMARY KEY, initiative_id TEXT NOT NULL REFERENCES initiatives(id), repository_id TEXT NOT NULL REFERENCES code_repositories(id), branch TEXT NOT NULL, worktree_path TEXT NOT NULL UNIQUE, status TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL);
          CREATE UNIQUE INDEX IF NOT EXISTS active_environment_per_initiative ON code_environments(initiative_id) WHERE status = 'active';
          INSERT OR IGNORE INTO schema_migrations(version) VALUES (4);")?;
        Ok(Self { connection: Mutex::new(connection) })
    }
    pub fn save_repository(&self, value: &CodeRepository) -> Result<(), CodeEnvironmentStoreError> {
        self.connection()?.execute("INSERT INTO code_repositories(id, project_id, name, root_path) VALUES(?1,?2,?3,?4) ON CONFLICT(project_id) DO UPDATE SET name=excluded.name, root_path=excluded.root_path", params![value.id().as_str(),value.project_id().as_str(),value.name(),value.root_path()])?;
        Ok(())
    }
    pub fn repository_for_project(
        &self,
        project_id: &LocalId,
    ) -> Result<Option<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, project_id, name, root_path FROM code_repositories WHERE project_id=?1",
        )?;
        let mut rows = statement.query(params![project_id.as_str()])?;
        Ok(rows.next()?.map(repository_row).transpose()?)
    }
    pub fn repository_for_initiative(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<CodeRepository>, CodeEnvironmentStoreError> {
        let connection = self.connection()?;
        let mut statement=connection.prepare("SELECT r.id,r.project_id,r.name,r.root_path FROM code_repositories r JOIN initiatives i ON i.project_id=r.project_id WHERE i.id=?1")?;
        let mut rows = statement.query(params![initiative_id.as_str()])?;
        Ok(rows.next()?.map(repository_row).transpose()?)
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
    fn connection(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, Connection>, CodeEnvironmentStoreError> {
        self.connection.lock().map_err(|_| CodeEnvironmentStoreError::Lock)
    }
}
fn repository_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CodeRepository> {
    Ok(CodeRepository::restore(
        local_id(row.get(0)?)?,
        local_id(row.get(1)?)?,
        row.get(2)?,
        row.get(3)?,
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
