use std::{path::Path, sync::Mutex, time::Duration};

use rusqlite::{backup::Backup, params, Connection};

use crate::{
    application::{WorkspaceRepository, WorkspaceSearchItem, WorkspaceSearchKind},
    domain::{
        Artifact, Brief, Decision, Initiative, InitiativeStatus, LocalId, Project, ProjectStatus,
        Task, TaskPriority, TaskStatus, TimelineActor, TimelineEntry,
    },
};

/// SQLite repository for non-sensitive local planning data.
pub struct SqliteWorkspaceStore {
    connection: Mutex<Connection>,
}

impl SqliteWorkspaceStore {
    pub fn open(database_path: impl AsRef<std::path::Path>) -> Result<Self, WorkspaceStoreError> {
        let database_path = database_path.as_ref();
        if let Some(parent) = database_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(database_path)?;
        migrate(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }
}

impl WorkspaceRepository for SqliteWorkspaceStore {
    type Error = WorkspaceStoreError;

    fn save_project(&self, project: &Project) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO projects (id, name, status, created_at_epoch_millis, updated_at_epoch_millis)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, status = excluded.status,
                 updated_at_epoch_millis = excluded.updated_at_epoch_millis",
            params![project.id().as_str(), project.name(), project_status_to_storage(project.status()), project.created_at_epoch_millis(), project.updated_at_epoch_millis()],
        )?;
        Ok(())
    }

    fn get_project(&self, id: &LocalId) -> Result<Option<Project>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, name, status, created_at_epoch_millis, updated_at_epoch_millis FROM projects WHERE id = ?1")?;
        let mut rows = statement.query(params![id.as_str()])?;
        Ok(rows.next()?.map(project_from_row).transpose()?)
    }

    fn list_projects(&self, status: ProjectStatus) -> Result<Vec<Project>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, name, status, created_at_epoch_millis, updated_at_epoch_millis FROM projects WHERE status = ?1 ORDER BY updated_at_epoch_millis DESC")?;
        let projects = statement
            .query_map(params![project_status_to_storage(status)], project_from_row)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(WorkspaceStoreError::from)?;
        Ok(projects)
    }

    fn save_initiative(&self, initiative: &Initiative) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO initiatives (id, project_id, title, objective, status, created_at_epoch_millis, updated_at_epoch_millis)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET title = excluded.title, objective = excluded.objective,
                status = excluded.status, updated_at_epoch_millis = excluded.updated_at_epoch_millis",
            params![initiative.id().as_str(), initiative.project_id().as_str(), initiative.title(), initiative.objective(), initiative_status_to_storage(initiative.status()), initiative.created_at_epoch_millis(), initiative.updated_at_epoch_millis()],
        )?;
        Ok(())
    }

    fn get_initiative(&self, id: &LocalId) -> Result<Option<Initiative>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, project_id, title, objective, status, created_at_epoch_millis, updated_at_epoch_millis FROM initiatives WHERE id = ?1")?;
        let mut rows = statement.query(params![id.as_str()])?;
        Ok(rows.next()?.map(initiative_from_row).transpose()?)
    }

    fn list_initiatives(&self, project_id: &LocalId) -> Result<Vec<Initiative>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, project_id, title, objective, status, created_at_epoch_millis, updated_at_epoch_millis FROM initiatives WHERE project_id = ?1 ORDER BY updated_at_epoch_millis DESC")?;
        let initiatives = statement
            .query_map(params![project_id.as_str()], initiative_from_row)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(WorkspaceStoreError::from)?;
        Ok(initiatives)
    }

    fn save_task(&self, task: &Task) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO tasks (id, initiative_id, title, status, priority, created_at_epoch_millis, updated_at_epoch_millis)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET title = excluded.title, status = excluded.status,
                priority = excluded.priority, updated_at_epoch_millis = excluded.updated_at_epoch_millis",
            params![task.id().as_str(), task.initiative_id().as_str(), task.title(), task_status_to_storage(task.status()), task_priority_to_storage(task.priority()), task.created_at_epoch_millis(), task.updated_at_epoch_millis()],
        )?;
        Ok(())
    }

    fn get_task(&self, id: &LocalId) -> Result<Option<Task>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, initiative_id, title, status, priority, created_at_epoch_millis, updated_at_epoch_millis FROM tasks WHERE id = ?1")?;
        let mut rows = statement.query(params![id.as_str()])?;
        Ok(rows.next()?.map(task_from_row).transpose()?)
    }

    fn list_tasks(&self, initiative_id: &LocalId) -> Result<Vec<Task>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, initiative_id, title, status, priority, created_at_epoch_millis, updated_at_epoch_millis FROM tasks WHERE initiative_id = ?1 ORDER BY created_at_epoch_millis ASC")?;
        let tasks = statement
            .query_map(params![initiative_id.as_str()], task_from_row)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(WorkspaceStoreError::from)?;
        Ok(tasks)
    }

    fn save_timeline_entry(&self, entry: &TimelineEntry) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO timeline_entries (id, initiative_id, actor, action, occurred_at_epoch_millis) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![entry.id().as_str(), entry.initiative_id().as_str(), actor_to_storage(entry.actor()), entry.action(), entry.occurred_at_epoch_millis()],
        )?;
        Ok(())
    }

    fn save_brief(&self, brief: &Brief) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute(
            "INSERT INTO briefs (initiative_id, scope, out_of_scope, acceptance_criteria, risks, updated_at_epoch_millis) VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT(initiative_id) DO UPDATE SET scope = excluded.scope, out_of_scope = excluded.out_of_scope, acceptance_criteria = excluded.acceptance_criteria, risks = excluded.risks, updated_at_epoch_millis = excluded.updated_at_epoch_millis",
            params![brief.initiative_id().as_str(), brief.scope(), brief.out_of_scope(), brief.acceptance_criteria(), brief.risks(), brief.updated_at_epoch_millis()],
        )?;
        Ok(())
    }

    fn get_brief(&self, initiative_id: &LocalId) -> Result<Option<Brief>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT initiative_id, scope, out_of_scope, acceptance_criteria, risks, updated_at_epoch_millis FROM briefs WHERE initiative_id = ?1")?;
        let mut rows = statement.query(params![initiative_id.as_str()])?;
        Ok(rows.next()?.map(brief_from_row).transpose()?)
    }

    fn save_decision(&self, decision: &Decision) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute("INSERT INTO decisions (id, initiative_id, summary, rationale, decided_at_epoch_millis) VALUES (?1, ?2, ?3, ?4, ?5)", params![decision.id().as_str(), decision.initiative_id().as_str(), decision.summary(), decision.rationale(), decision.decided_at_epoch_millis()])?;
        Ok(())
    }

    fn list_decisions(&self, initiative_id: &LocalId) -> Result<Vec<Decision>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, initiative_id, summary, rationale, decided_at_epoch_millis FROM decisions WHERE initiative_id = ?1 ORDER BY decided_at_epoch_millis DESC, id DESC")?;
        let decisions = statement
            .query_map(params![initiative_id.as_str()], decision_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(decisions)
    }

    fn save_artifact(&self, artifact: &Artifact) -> Result<(), Self::Error> {
        let connection = self.connection()?;
        connection.execute("INSERT INTO artifacts (id, initiative_id, title, content, created_at_epoch_millis) VALUES (?1, ?2, ?3, ?4, ?5)", params![artifact.id().as_str(), artifact.initiative_id().as_str(), artifact.title(), artifact.content(), artifact.created_at_epoch_millis()])?;
        Ok(())
    }

    fn list_artifacts(&self, initiative_id: &LocalId) -> Result<Vec<Artifact>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, initiative_id, title, content, created_at_epoch_millis FROM artifacts WHERE initiative_id = ?1 ORDER BY created_at_epoch_millis DESC, id DESC")?;
        let artifacts = statement
            .query_map(params![initiative_id.as_str()], artifact_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(artifacts)
    }

    fn search(
        &self,
        query: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<WorkspaceSearchItem>, Self::Error> {
        let connection = self.connection()?;
        let pattern = format!("%{query}%");
        let mut statement = connection.prepare(
            "SELECT id, kind, title, detail FROM (
               SELECT id, 'project' AS kind, name AS title, '' AS detail FROM projects WHERE name LIKE ?1
               UNION ALL SELECT id, 'initiative', title, objective FROM initiatives WHERE title LIKE ?2 OR objective LIKE ?3
               UNION ALL SELECT id, 'task', title, '' FROM tasks WHERE title LIKE ?4
               UNION ALL SELECT id, 'decision', summary, rationale FROM decisions WHERE summary LIKE ?5 OR rationale LIKE ?6
               UNION ALL SELECT id, 'artifact', title, content FROM artifacts WHERE title LIKE ?7 OR content LIKE ?8
             ) ORDER BY title COLLATE NOCASE ASC LIMIT ?9 OFFSET ?10",
        )?;
        let rows = statement.query_map(
            params![
                pattern,
                pattern,
                pattern,
                pattern,
                pattern,
                pattern,
                pattern,
                pattern,
                i64::from(limit),
                i64::from(offset)
            ],
            |row| {
                let kind: String = row.get(1)?;
                Ok(WorkspaceSearchItem {
                    id: row.get(0)?,
                    kind: search_kind_from_storage(&kind)?,
                    title: row.get(2)?,
                    detail: row.get(3)?,
                })
            },
        )?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn export_backup(&self, target: &Path) -> Result<(), Self::Error> {
        if target.exists() {
            return Err(WorkspaceStoreError::BackupTargetExists);
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let source = self.connection()?;
        let mut destination = Connection::open(target)?;
        let backup = Backup::new(&source, &mut destination)?;
        backup.run_to_completion(32, Duration::from_millis(1), None)?;
        Ok(())
    }

    fn list_timeline(
        &self,
        initiative_id: &LocalId,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<TimelineEntry>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare("SELECT id, initiative_id, actor, action, occurred_at_epoch_millis FROM timeline_entries WHERE initiative_id = ?1 ORDER BY occurred_at_epoch_millis DESC, id DESC LIMIT ?2 OFFSET ?3")?;
        let entries = statement
            .query_map(
                params![initiative_id.as_str(), i64::from(limit), i64::from(offset)],
                timeline_from_row,
            )?
            .collect::<Result<Vec<_>, _>>()
            .map_err(WorkspaceStoreError::from)?;
        Ok(entries)
    }
}

impl SqliteWorkspaceStore {
    fn connection(&self) -> Result<std::sync::MutexGuard<'_, Connection>, WorkspaceStoreError> {
        self.connection.lock().map_err(|_| WorkspaceStoreError::LockUnavailable)
    }
}

fn migrate(connection: &Connection) -> Result<(), WorkspaceStoreError> {
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY);
         CREATE TABLE IF NOT EXISTS projects (
           id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, status TEXT NOT NULL,
           created_at_epoch_millis INTEGER NOT NULL, updated_at_epoch_millis INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS initiatives (
           id TEXT PRIMARY KEY NOT NULL, project_id TEXT NOT NULL REFERENCES projects(id),
           title TEXT NOT NULL, objective TEXT NOT NULL, status TEXT NOT NULL,
           created_at_epoch_millis INTEGER NOT NULL, updated_at_epoch_millis INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS initiatives_project_idx ON initiatives(project_id, updated_at_epoch_millis DESC);
         CREATE TABLE IF NOT EXISTS tasks (
           id TEXT PRIMARY KEY NOT NULL, initiative_id TEXT NOT NULL REFERENCES initiatives(id),
           title TEXT NOT NULL, status TEXT NOT NULL, priority TEXT NOT NULL,
           created_at_epoch_millis INTEGER NOT NULL, updated_at_epoch_millis INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS tasks_initiative_idx ON tasks(initiative_id, created_at_epoch_millis);
         CREATE TABLE IF NOT EXISTS timeline_entries (
           id TEXT PRIMARY KEY NOT NULL, initiative_id TEXT NOT NULL REFERENCES initiatives(id),
           actor TEXT NOT NULL, action TEXT NOT NULL, occurred_at_epoch_millis INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS timeline_initiative_idx ON timeline_entries(initiative_id, occurred_at_epoch_millis DESC);
         INSERT OR IGNORE INTO schema_migrations (version) VALUES (2);
         CREATE TABLE IF NOT EXISTS briefs (
           initiative_id TEXT PRIMARY KEY NOT NULL REFERENCES initiatives(id), scope TEXT NOT NULL,
           out_of_scope TEXT NOT NULL, acceptance_criteria TEXT NOT NULL, risks TEXT NOT NULL,
           updated_at_epoch_millis INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS decisions (
           id TEXT PRIMARY KEY NOT NULL, initiative_id TEXT NOT NULL REFERENCES initiatives(id),
           summary TEXT NOT NULL, rationale TEXT NOT NULL, decided_at_epoch_millis INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS decisions_initiative_idx ON decisions(initiative_id, decided_at_epoch_millis DESC);
         CREATE TABLE IF NOT EXISTS artifacts (
           id TEXT PRIMARY KEY NOT NULL, initiative_id TEXT NOT NULL REFERENCES initiatives(id),
           title TEXT NOT NULL, content TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS artifacts_initiative_idx ON artifacts(initiative_id, created_at_epoch_millis DESC);
         INSERT OR IGNORE INTO schema_migrations (version) VALUES (3);",
    )?;
    Ok(())
}

fn project_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Project> {
    let status: String = row.get(2)?;
    Ok(Project::restore(
        id(row.get(0)?)?,
        row.get(1)?,
        project_status_from_storage(&status)?,
        row.get(3)?,
        row.get(4)?,
    ))
}
fn initiative_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Initiative> {
    let status: String = row.get(4)?;
    Ok(Initiative::restore(
        id(row.get(0)?)?,
        id(row.get(1)?)?,
        row.get(2)?,
        row.get(3)?,
        initiative_status_from_storage(&status)?,
        row.get(5)?,
        row.get(6)?,
    ))
}
fn task_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    let status: String = row.get(3)?;
    let priority: String = row.get(4)?;
    Ok(Task::restore(
        id(row.get(0)?)?,
        id(row.get(1)?)?,
        row.get(2)?,
        task_status_from_storage(&status)?,
        task_priority_from_storage(&priority)?,
        row.get(5)?,
        row.get(6)?,
    ))
}
fn timeline_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TimelineEntry> {
    let actor: String = row.get(2)?;
    Ok(TimelineEntry::restore(
        id(row.get(0)?)?,
        id(row.get(1)?)?,
        actor_from_storage(&actor)?,
        row.get(3)?,
        row.get(4)?,
    ))
}
fn brief_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Brief> {
    Ok(Brief::restore(
        id(row.get(0)?)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
    ))
}
fn decision_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Decision> {
    Ok(Decision::restore(id(row.get(0)?)?, id(row.get(1)?)?, row.get(2)?, row.get(3)?, row.get(4)?))
}
fn artifact_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Artifact> {
    Ok(Artifact::restore(id(row.get(0)?)?, id(row.get(1)?)?, row.get(2)?, row.get(3)?, row.get(4)?))
}
fn id(value: String) -> rusqlite::Result<LocalId> {
    LocalId::new(value).map_err(|_| rusqlite::Error::InvalidQuery)
}
fn project_status_to_storage(value: ProjectStatus) -> &'static str {
    match value {
        ProjectStatus::Active => "active",
        ProjectStatus::Archived => "archived",
    }
}
fn project_status_from_storage(value: &str) -> rusqlite::Result<ProjectStatus> {
    match value {
        "active" => Ok(ProjectStatus::Active),
        "archived" => Ok(ProjectStatus::Archived),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}
fn initiative_status_to_storage(value: InitiativeStatus) -> &'static str {
    match value {
        InitiativeStatus::Intake => "intake",
        InitiativeStatus::Discovery => "discovery",
        InitiativeStatus::Planned => "planned",
        InitiativeStatus::InProgress => "in_progress",
        InitiativeStatus::InReview => "in_review",
        InitiativeStatus::Delivered => "delivered",
        InitiativeStatus::Blocked => "blocked",
        InitiativeStatus::Archived => "archived",
    }
}
fn initiative_status_from_storage(value: &str) -> rusqlite::Result<InitiativeStatus> {
    match value {
        "intake" => Ok(InitiativeStatus::Intake),
        "discovery" => Ok(InitiativeStatus::Discovery),
        "planned" => Ok(InitiativeStatus::Planned),
        "in_progress" => Ok(InitiativeStatus::InProgress),
        "in_review" => Ok(InitiativeStatus::InReview),
        "delivered" => Ok(InitiativeStatus::Delivered),
        "blocked" => Ok(InitiativeStatus::Blocked),
        "archived" => Ok(InitiativeStatus::Archived),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}
fn task_status_to_storage(value: TaskStatus) -> &'static str {
    match value {
        TaskStatus::Todo => "todo",
        TaskStatus::InProgress => "in_progress",
        TaskStatus::Done => "done",
        TaskStatus::Cancelled => "cancelled",
    }
}
fn task_status_from_storage(value: &str) -> rusqlite::Result<TaskStatus> {
    match value {
        "todo" => Ok(TaskStatus::Todo),
        "in_progress" => Ok(TaskStatus::InProgress),
        "done" => Ok(TaskStatus::Done),
        "cancelled" => Ok(TaskStatus::Cancelled),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}
fn task_priority_to_storage(value: TaskPriority) -> &'static str {
    match value {
        TaskPriority::Low => "low",
        TaskPriority::Normal => "normal",
        TaskPriority::High => "high",
        TaskPriority::Urgent => "urgent",
    }
}
fn task_priority_from_storage(value: &str) -> rusqlite::Result<TaskPriority> {
    match value {
        "low" => Ok(TaskPriority::Low),
        "normal" => Ok(TaskPriority::Normal),
        "high" => Ok(TaskPriority::High),
        "urgent" => Ok(TaskPriority::Urgent),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}
fn actor_to_storage(value: TimelineActor) -> &'static str {
    match value {
        TimelineActor::Human => "human",
        TimelineActor::Agent => "agent",
        TimelineActor::Integration => "integration",
    }
}
fn actor_from_storage(value: &str) -> rusqlite::Result<TimelineActor> {
    match value {
        "human" => Ok(TimelineActor::Human),
        "agent" => Ok(TimelineActor::Agent),
        "integration" => Ok(TimelineActor::Integration),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}
fn search_kind_from_storage(value: &str) -> rusqlite::Result<WorkspaceSearchKind> {
    match value {
        "project" => Ok(WorkspaceSearchKind::Project),
        "initiative" => Ok(WorkspaceSearchKind::Initiative),
        "task" => Ok(WorkspaceSearchKind::Task),
        "decision" => Ok(WorkspaceSearchKind::Decision),
        "artifact" => Ok(WorkspaceSearchKind::Artifact),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

#[derive(Debug)]
pub enum WorkspaceStoreError {
    Io(std::io::Error),
    Sql(rusqlite::Error),
    LockUnavailable,
    BackupTargetExists,
}
impl From<std::io::Error> for WorkspaceStoreError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
impl From<rusqlite::Error> for WorkspaceStoreError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sql(value)
    }
}
impl std::fmt::Display for WorkspaceStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BackupTargetExists => formatter.write_str("Já existe um backup nesse destino."),
            _ => formatter.write_str("Não foi possível acessar os dados locais do Orbit."),
        }
    }
}
impl std::error::Error for WorkspaceStoreError {}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::SqliteWorkspaceStore;
    use crate::{
        application::WorkspaceService,
        domain::{InitiativeStatus, TaskPriority},
    };
    #[test]
    fn persists_searches_and_restores_a_workspace_from_backup() {
        let database_path = temporary_path("workspace");
        let backup_path = temporary_path("backup");
        let (project_id, initiative_id) = {
            let service =
                WorkspaceService::new(SqliteWorkspaceStore::open(&database_path).unwrap());
            let project = service.create_project("Orbit").unwrap();
            let initiative =
                service.create_initiative(project.id(), "Local data", "Persist it").unwrap();
            let planned =
                service.transition_initiative(initiative.id(), InitiativeStatus::Planned).unwrap();
            service.create_task(planned.id(), "Write migration", TaskPriority::High).unwrap();
            assert_eq!(service.search("migration", 0, 20).unwrap().len(), 1);
            service.export_backup(&backup_path).unwrap();
            (project.id().clone(), initiative.id().clone())
        };

        {
            let restored = WorkspaceService::new(SqliteWorkspaceStore::open(&backup_path).unwrap());
            assert_eq!(restored.list_initiatives(&project_id).unwrap().len(), 1);
            assert_eq!(restored.list_tasks(&initiative_id).unwrap().len(), 1);
            assert_eq!(restored.list_timeline(&initiative_id, 0, 20).unwrap().len(), 3);
        }

        fs::remove_file(database_path).unwrap();
        fs::remove_file(backup_path).unwrap();
    }

    fn temporary_path(label: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        env::temp_dir().join(format!("orbit-{label}-{nonce}.sqlite3"))
    }
}
