use std::{path::Path, sync::Mutex};

use rusqlite::{params, Connection};

use crate::{
    application::CodexSessionRepository,
    domain::{CodexSession, CodexSessionId, CodexSessionStatus, LocalId},
};

/// SQLite journal for durable, non-content Codex session metadata.
pub struct SqliteCodexSessionStore {
    connection: Mutex<Connection>,
}

impl SqliteCodexSessionStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CodexSessionStoreError> {
        let connection = Connection::open(path)?;
        migrate(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }

    /// Stores only the safe lifecycle category and timestamp, never provider payloads.
    pub fn record_event(
        &self,
        session_id: &CodexSessionId,
        kind: &str,
        occurred_at_epoch_millis: i64,
    ) -> Result<(), CodexSessionStoreError> {
        self.connection()?.execute(
            "INSERT INTO codex_session_events (session_id, kind, occurred_at_epoch_millis) VALUES (?1, ?2, ?3)",
            params![session_id.as_str(), kind, occurred_at_epoch_millis],
        )?;
        Ok(())
    }

    #[cfg(test)]
    fn event_count(&self, session_id: &CodexSessionId) -> Result<u32, CodexSessionStoreError> {
        self.connection()?
            .query_row(
                "SELECT COUNT(*) FROM codex_session_events WHERE session_id=?1",
                params![session_id.as_str()],
                |row| row.get(0),
            )
            .map_err(CodexSessionStoreError::from)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, CodexSessionStoreError> {
        let connection = Connection::open_in_memory()?;
        connection.execute_batch(
            "CREATE TABLE initiatives (id TEXT PRIMARY KEY);
             CREATE TABLE code_environments (id TEXT PRIMARY KEY);",
        )?;
        migrate(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }
}

impl CodexSessionRepository for SqliteCodexSessionStore {
    type Error = CodexSessionStoreError;

    fn save(&self, session: &CodexSession) -> Result<(), Self::Error> {
        self.connection()?.execute(
            "INSERT INTO codex_sessions (id, initiative_id, environment_id, runtime_thread_id, status, started_at_epoch_millis, updated_at_epoch_millis)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, updated_at_epoch_millis=excluded.updated_at_epoch_millis",
            params![
                session.id().as_str(),
                session.initiative_id().as_str(),
                session.environment_id().as_str(),
                session.runtime_thread_id(),
                status_to_storage(session.status()),
                session.started_at_epoch_millis(),
                session.updated_at_epoch_millis(),
            ],
        )?;
        Ok(())
    }

    fn find_by_initiative(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<CodexSession>, Self::Error> {
        let connection = self.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, initiative_id, environment_id, runtime_thread_id, status, started_at_epoch_millis, updated_at_epoch_millis
             FROM codex_sessions WHERE initiative_id=?1 ORDER BY started_at_epoch_millis DESC LIMIT 1",
        )?;
        let mut rows = statement.query(params![initiative_id.as_str()])?;
        Ok(rows.next().map_err(CodexSessionStoreError::from)?.map(row_to_session).transpose()?)
    }

    fn recover_active(&self, now: i64) -> Result<usize, Self::Error> {
        let changed = self.connection()?.execute(
            "UPDATE codex_sessions SET status='recovery_required', updated_at_epoch_millis=?1 WHERE status='active'",
            params![now],
        )?;
        Ok(changed)
    }
}

fn migrate(connection: &Connection) -> Result<(), CodexSessionStoreError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS codex_sessions (
             id TEXT PRIMARY KEY NOT NULL,
             initiative_id TEXT NOT NULL REFERENCES initiatives(id),
             environment_id TEXT NOT NULL REFERENCES code_environments(id),
             runtime_thread_id TEXT NOT NULL,
             status TEXT NOT NULL,
             started_at_epoch_millis INTEGER NOT NULL,
             updated_at_epoch_millis INTEGER NOT NULL
         );
         CREATE UNIQUE INDEX IF NOT EXISTS active_codex_session_per_initiative
             ON codex_sessions(initiative_id) WHERE status='active';
         CREATE INDEX IF NOT EXISTS codex_sessions_initiative_idx
             ON codex_sessions(initiative_id, started_at_epoch_millis DESC);
         CREATE TABLE IF NOT EXISTS codex_session_events (
             id INTEGER PRIMARY KEY,
             session_id TEXT NOT NULL REFERENCES codex_sessions(id),
             kind TEXT NOT NULL,
             occurred_at_epoch_millis INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS codex_session_events_session_idx
             ON codex_session_events(session_id, occurred_at_epoch_millis);",
    )?;
    Ok(())
}

fn row_to_session(row: &rusqlite::Row<'_>) -> rusqlite::Result<CodexSession> {
    let status = match row.get::<_, String>(4)?.as_str() {
        "active" => CodexSessionStatus::Active,
        "completed" => CodexSessionStatus::Completed,
        "failed" => CodexSessionStatus::Failed,
        "interrupted" => CodexSessionStatus::Interrupted,
        "recovery_required" => CodexSessionStatus::RecoveryRequired,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    Ok(CodexSession::restore(
        CodexSessionId::new(row.get::<_, String>(0)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
        LocalId::new(row.get::<_, String>(1)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
        LocalId::new(row.get::<_, String>(2)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
        row.get(3)?,
        status,
        row.get(5)?,
        row.get(6)?,
    ))
}

const fn status_to_storage(value: CodexSessionStatus) -> &'static str {
    match value {
        CodexSessionStatus::Active => "active",
        CodexSessionStatus::Completed => "completed",
        CodexSessionStatus::Failed => "failed",
        CodexSessionStatus::Interrupted => "interrupted",
        CodexSessionStatus::RecoveryRequired => "recovery_required",
    }
}

impl SqliteCodexSessionStore {
    fn connection(&self) -> Result<std::sync::MutexGuard<'_, Connection>, CodexSessionStoreError> {
        self.connection.lock().map_err(|_| CodexSessionStoreError::LockUnavailable)
    }
}

#[derive(Debug)]
pub enum CodexSessionStoreError {
    Sql(rusqlite::Error),
    LockUnavailable,
}
impl From<rusqlite::Error> for CodexSessionStoreError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sql(value)
    }
}
impl std::fmt::Display for CodexSessionStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Não foi possível acessar o registro local de sessões Codex.")
    }
}
impl std::error::Error for CodexSessionStoreError {}

#[cfg(test)]
mod tests {
    use super::SqliteCodexSessionStore;
    use crate::{
        application::CodexSessionRepository,
        domain::{CodexSession, CodexSessionId, CodexSessionStatus, LocalId},
    };

    #[test]
    fn persists_session_metadata_and_marks_active_sessions_for_recovery() {
        let store = SqliteCodexSessionStore::open_in_memory().expect("journal should open");
        let initiative = LocalId::new("initiative-1").expect("valid id");
        let session = CodexSession::start(
            CodexSessionId::new("session-1").expect("valid id"),
            initiative.clone(),
            LocalId::new("environment-1").expect("valid id"),
            "opaque-runtime-thread".to_owned(),
            10,
        )
        .expect("session should be valid");
        store
            .connection()
            .expect("connection should be available")
            .execute_batch(
                "INSERT INTO initiatives(id) VALUES ('initiative-1');
                 INSERT INTO code_environments(id) VALUES ('environment-1');",
            )
            .expect("parent records should exist");
        store.save(&session).expect("session should save");
        store.record_event(session.id(), "started", 11).expect("event should save");
        assert_eq!(store.event_count(session.id()).expect("event should query"), 1);

        assert_eq!(store.recover_active(20).expect("recovery should work"), 1);
        let restored = store
            .find_by_initiative(&initiative)
            .expect("query should work")
            .expect("session should exist");
        assert_eq!(restored.status(), CodexSessionStatus::RecoveryRequired);
    }
}
