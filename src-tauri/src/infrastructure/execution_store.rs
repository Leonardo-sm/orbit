use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use rusqlite::{params, Connection};

use crate::{
    application::ExecutionMetadataRepository,
    domain::{AgentRuntimeId, ExecutionId, ExecutionMetadata, ExecutionStatus},
};

/// SQLite journal for non-sensitive worker execution metadata.
pub struct SqliteExecutionStore {
    connection: Mutex<Connection>,
}

impl SqliteExecutionStore {
    pub fn open(database_path: impl Into<PathBuf>) -> Result<Self, ExecutionStoreError> {
        let database_path = database_path.into();

        ensure_parent_directory(&database_path)?;
        let connection = Connection::open(database_path)?;
        migrate(&connection)?;

        Ok(Self { connection: Mutex::new(connection) })
    }

    #[cfg(test)]
    fn open_in_memory() -> Result<Self, ExecutionStoreError> {
        let connection = Connection::open_in_memory()?;
        migrate(&connection)?;

        Ok(Self { connection: Mutex::new(connection) })
    }
}

impl ExecutionMetadataRepository for SqliteExecutionStore {
    type Error = ExecutionStoreError;

    fn save(&self, execution: &ExecutionMetadata) -> Result<(), Self::Error> {
        let connection =
            self.connection.lock().map_err(|_| ExecutionStoreError::LockUnavailable)?;

        connection.execute(
            "
            INSERT INTO execution_metadata (
                id, runtime, status, started_at_epoch_millis, updated_at_epoch_millis
            ) VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT(id) DO UPDATE SET
                runtime = excluded.runtime,
                status = excluded.status,
                started_at_epoch_millis = excluded.started_at_epoch_millis,
                updated_at_epoch_millis = excluded.updated_at_epoch_millis
            ",
            params![
                execution.id().as_str(),
                runtime_to_storage(execution.runtime()),
                status_to_storage(execution.status()),
                execution.started_at_epoch_millis(),
                execution.updated_at_epoch_millis(),
            ],
        )?;

        Ok(())
    }

    fn list_with_status(
        &self,
        status: ExecutionStatus,
    ) -> Result<Vec<ExecutionMetadata>, Self::Error> {
        let connection =
            self.connection.lock().map_err(|_| ExecutionStoreError::LockUnavailable)?;
        let mut statement = connection.prepare(
            "
            SELECT id, runtime, status, started_at_epoch_millis, updated_at_epoch_millis
            FROM execution_metadata
            WHERE status = ?1
            ORDER BY started_at_epoch_millis ASC
            ",
        )?;
        let rows = statement.query_map(params![status_to_storage(status)], row_to_execution)?;

        rows.collect::<Result<Vec<_>, _>>().map_err(ExecutionStoreError::from)
    }
}

fn ensure_parent_directory(database_path: &Path) -> Result<(), ExecutionStoreError> {
    if let Some(parent) = database_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    Ok(())
}

fn migrate(connection: &Connection) -> Result<(), ExecutionStoreError> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY
        );

        CREATE TABLE IF NOT EXISTS execution_metadata (
            id TEXT PRIMARY KEY NOT NULL,
            runtime TEXT NOT NULL,
            status TEXT NOT NULL,
            started_at_epoch_millis INTEGER NOT NULL,
            updated_at_epoch_millis INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS execution_metadata_status_idx
            ON execution_metadata (status, started_at_epoch_millis);

        INSERT OR IGNORE INTO schema_migrations (version) VALUES (1);
        ",
    )?;

    Ok(())
}

fn row_to_execution(row: &rusqlite::Row<'_>) -> rusqlite::Result<ExecutionMetadata> {
    let id = row.get::<_, String>(0)?;
    let runtime = row.get::<_, String>(1)?;
    let status = row.get::<_, String>(2)?;
    let started_at_epoch_millis = row.get(3)?;
    let updated_at_epoch_millis = row.get(4)?;

    execution_from_storage(&id, &runtime, &status, started_at_epoch_millis, updated_at_epoch_millis)
        .map_err(|_| rusqlite::Error::InvalidQuery)
}

fn execution_from_storage(
    id: &str,
    runtime: &str,
    status: &str,
    started_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
) -> Result<ExecutionMetadata, ExecutionStoreError> {
    Ok(ExecutionMetadata::restore(
        ExecutionId::new(id).map_err(|_| ExecutionStoreError::InvalidPersistedMetadata)?,
        runtime_from_storage(runtime)?,
        status_from_storage(status)?,
        started_at_epoch_millis,
        updated_at_epoch_millis,
    ))
}

const fn runtime_to_storage(runtime: AgentRuntimeId) -> &'static str {
    match runtime {
        AgentRuntimeId::Codex => "codex",
    }
}

fn runtime_from_storage(value: &str) -> Result<AgentRuntimeId, ExecutionStoreError> {
    match value {
        "codex" => Ok(AgentRuntimeId::Codex),
        _ => Err(ExecutionStoreError::InvalidPersistedMetadata),
    }
}

const fn status_to_storage(status: ExecutionStatus) -> &'static str {
    match status {
        ExecutionStatus::Running => "running",
        ExecutionStatus::Completed => "completed",
        ExecutionStatus::Failed => "failed",
        ExecutionStatus::Interrupted => "interrupted",
        ExecutionStatus::RecoveryRequired => "recovery_required",
    }
}

fn status_from_storage(value: &str) -> Result<ExecutionStatus, ExecutionStoreError> {
    match value {
        "running" => Ok(ExecutionStatus::Running),
        "completed" => Ok(ExecutionStatus::Completed),
        "failed" => Ok(ExecutionStatus::Failed),
        "interrupted" => Ok(ExecutionStatus::Interrupted),
        "recovery_required" => Ok(ExecutionStatus::RecoveryRequired),
        _ => Err(ExecutionStoreError::InvalidPersistedMetadata),
    }
}

#[derive(Debug)]
pub enum ExecutionStoreError {
    Io(std::io::Error),
    Sql(rusqlite::Error),
    LockUnavailable,
    InvalidPersistedMetadata,
}

impl From<std::io::Error> for ExecutionStoreError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for ExecutionStoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl std::fmt::Display for ExecutionStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(_) | Self::Sql(_) | Self::LockUnavailable => {
                formatter.write_str("Não foi possível acessar o registro local de execuções.")
            }
            Self::InvalidPersistedMetadata => {
                formatter.write_str("O registro local de execuções contém dados inválidos.")
            }
        }
    }
}

impl std::error::Error for ExecutionStoreError {}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use crate::{
        application::{ExecutionMetadataRepository, ExecutionRecoveryService},
        domain::{AgentRuntimeId, ExecutionId, ExecutionMetadata, ExecutionStatus},
    };

    use super::SqliteExecutionStore;

    #[test]
    fn saves_and_reads_execution_metadata() {
        let store = SqliteExecutionStore::open_in_memory().expect("in-memory store should open");
        let execution = ExecutionMetadata::started(
            ExecutionId::new("execution-1").expect("id should be valid"),
            AgentRuntimeId::Codex,
            10,
        );

        store.save(&execution).expect("execution should be saved");
        let stored = store
            .list_with_status(ExecutionStatus::Running)
            .expect("running executions should be listed");

        assert_eq!(stored, vec![execution]);
    }

    #[test]
    fn recovers_running_execution_after_reopening_the_database() {
        let database_path = temporary_database_path();
        let execution = ExecutionMetadata::started(
            ExecutionId::new("execution-after-restart").expect("id should be valid"),
            AgentRuntimeId::Codex,
            10,
        );

        {
            let store = SqliteExecutionStore::open(&database_path).expect("store should open");
            store.save(&execution).expect("execution should be saved");
        }

        {
            let store = SqliteExecutionStore::open(&database_path).expect("store should reopen");
            let service = ExecutionRecoveryService::new(store);
            let recovered = service.recover_after_restart(20).expect("recovery should succeed");

            assert_eq!(recovered.len(), 1);
            assert_eq!(recovered[0].status(), ExecutionStatus::RecoveryRequired);
        }

        fs::remove_file(database_path).expect("test database should be removed");
    }

    fn temporary_database_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after epoch")
            .as_nanos();

        env::temp_dir().join(format!("orbit-execution-store-{nonce}.sqlite3"))
    }
}
