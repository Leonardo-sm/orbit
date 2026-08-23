use std::{
    collections::HashMap,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    application::{
        CodeEnvironmentService, InteractiveAgentSession, WorkspaceRepository, WorkspaceService,
    },
    domain::{CodexSession, CodexSessionDomainError, CodexSessionId, CodexSessionStatus, LocalId},
    infrastructure::{
        CodexAppServerClient, CodexAppServerError, CodexAppServerGateway, CodexAppServerProcess,
        CodexSessionStoreError, SqliteCodexSessionStore, WorkspaceStoreError,
    },
};

/// Persistence port for the non-sensitive metadata of interactive sessions.
pub trait CodexSessionRepository {
    type Error;
    fn save(&self, session: &CodexSession) -> Result<(), Self::Error>;
    fn find_by_initiative(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<CodexSession>, Self::Error>;
    fn recover_active(&self, now: i64) -> Result<usize, Self::Error>;
}

/// Safe session metadata returned to a command handler. It intentionally omits
/// runtime IDs, paths, prompts, and any agent content.
#[derive(Debug, Clone)]
pub struct CodexSessionSummary {
    pub id: String,
    pub initiative_id: String,
    pub environment_id: String,
    pub status: CodexSessionStatus,
    pub started_at_epoch_millis: i64,
    pub updated_at_epoch_millis: i64,
}

/// Owns live App Server clients and their durable Orbit journal entries.
pub struct CodexSessionService {
    journal: SqliteCodexSessionStore,
    gateway: CodexAppServerGateway,
    live_sessions: Mutex<HashMap<String, CodexAppServerClient<CodexAppServerProcess>>>,
}

impl CodexSessionService {
    #[must_use]
    pub fn new(journal: SqliteCodexSessionStore) -> Self {
        Self {
            journal,
            gateway: CodexAppServerGateway::new("codex"),
            live_sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn recover_after_restart(&self) -> Result<usize, CodexSessionUseCaseError> {
        self.journal.recover_active(now()).map_err(CodexSessionUseCaseError::Journal)
    }

    pub fn start<R: WorkspaceRepository<Error = WorkspaceStoreError>>(
        &self,
        initiative_id: &LocalId,
        workspace: &WorkspaceService<R>,
        environments: &CodeEnvironmentService,
    ) -> Result<CodexSessionSummary, CodexSessionUseCaseError> {
        if workspace
            .initiative(initiative_id)
            .map_err(CodexSessionUseCaseError::Workspace)?
            .is_none()
        {
            return Err(CodexSessionUseCaseError::InitiativeMissing);
        }
        if self
            .journal
            .find_by_initiative(initiative_id)
            .map_err(CodexSessionUseCaseError::Journal)?
            .is_some_and(|session| session.status() == CodexSessionStatus::Active)
        {
            return Err(CodexSessionUseCaseError::ActiveSessionExists);
        }

        let environment = environments
            .environment(initiative_id)
            .map_err(CodexSessionUseCaseError::Environment)?
            .ok_or(CodexSessionUseCaseError::EnvironmentMissing)?;
        let working_directory = environments
            .working_directory(initiative_id)
            .map_err(CodexSessionUseCaseError::Environment)?;
        let _context = build_context(initiative_id, workspace)?;

        let mut client = self.gateway.start().map_err(CodexSessionUseCaseError::Runtime)?;
        client.initialize().map_err(CodexSessionUseCaseError::Runtime)?;
        let runtime_thread =
            client.start_thread(&working_directory).map_err(CodexSessionUseCaseError::Runtime)?;
        let timestamp = now();
        let session = CodexSession::start(
            CodexSessionId::new(LocalId::generate("codex-session").as_str())
                .map_err(CodexSessionUseCaseError::Domain)?,
            initiative_id.clone(),
            LocalId::new(environment.id)
                .map_err(|_| CodexSessionUseCaseError::EnvironmentMissing)?,
            runtime_thread.as_str().to_owned(),
            timestamp,
        )
        .map_err(CodexSessionUseCaseError::Domain)?;
        self.journal.save(&session).map_err(CodexSessionUseCaseError::Journal)?;
        self.journal
            .record_event(session.id(), "started", timestamp)
            .map_err(CodexSessionUseCaseError::Journal)?;
        self.live_sessions
            .lock()
            .map_err(|_| CodexSessionUseCaseError::Unavailable)?
            .insert(session.id().as_str().to_owned(), client);
        Ok(summary(session))
    }

    pub fn session(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<CodexSessionSummary>, CodexSessionUseCaseError> {
        self.journal
            .find_by_initiative(initiative_id)
            .map(|session| session.map(summary))
            .map_err(CodexSessionUseCaseError::Journal)
    }

    /// Explicitly ends a live session and records an interrupted state. The
    /// provider process is removed from the owner map before this returns.
    pub fn cancel(
        &self,
        initiative_id: &LocalId,
    ) -> Result<CodexSessionSummary, CodexSessionUseCaseError> {
        let session = self
            .journal
            .find_by_initiative(initiative_id)
            .map_err(CodexSessionUseCaseError::Journal)?
            .ok_or(CodexSessionUseCaseError::SessionMissing)?;
        if session.status() != CodexSessionStatus::Active {
            return Err(CodexSessionUseCaseError::SessionNotActive);
        }
        let mut client = self
            .live_sessions
            .lock()
            .map_err(|_| CodexSessionUseCaseError::Unavailable)?
            .remove(session.id().as_str())
            .ok_or(CodexSessionUseCaseError::SessionNotActive)?;
        client.close().map_err(CodexSessionUseCaseError::Runtime)?;
        let interrupted = session
            .transition_to(CodexSessionStatus::Interrupted, now())
            .map_err(CodexSessionUseCaseError::Domain)?;
        self.journal.save(&interrupted).map_err(CodexSessionUseCaseError::Journal)?;
        self.journal
            .record_event(interrupted.id(), "interrupted", interrupted.updated_at_epoch_millis())
            .map_err(CodexSessionUseCaseError::Journal)?;
        Ok(summary(interrupted))
    }
}

/// Short-lived contextual material. It is generated in Rust for the future
/// turn request and is neither journaled nor exposed to the WebView.
struct PreparedCodexContext {
    _brief: Option<String>,
    _tasks: Vec<String>,
    _decisions: Vec<String>,
}

fn build_context<R: WorkspaceRepository<Error = WorkspaceStoreError>>(
    initiative_id: &LocalId,
    workspace: &WorkspaceService<R>,
) -> Result<PreparedCodexContext, CodexSessionUseCaseError> {
    Ok(PreparedCodexContext {
        _brief: workspace
            .get_brief(initiative_id)
            .map_err(CodexSessionUseCaseError::Workspace)?
            .map(|brief| brief.scope().to_owned()),
        _tasks: workspace
            .list_tasks(initiative_id)
            .map_err(CodexSessionUseCaseError::Workspace)?
            .into_iter()
            .map(|task| task.title().to_owned())
            .collect(),
        _decisions: workspace
            .list_decisions(initiative_id)
            .map_err(CodexSessionUseCaseError::Workspace)?
            .into_iter()
            .map(|decision| decision.summary().to_owned())
            .collect(),
    })
}

fn summary(session: CodexSession) -> CodexSessionSummary {
    CodexSessionSummary {
        id: session.id().as_str().to_owned(),
        initiative_id: session.initiative_id().as_str().to_owned(),
        environment_id: session.environment_id().as_str().to_owned(),
        status: session.status(),
        started_at_epoch_millis: session.started_at_epoch_millis(),
        updated_at_epoch_millis: session.updated_at_epoch_millis(),
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |value| value.as_millis() as i64)
}

#[derive(Debug)]
pub enum CodexSessionUseCaseError {
    ActiveSessionExists,
    Domain(CodexSessionDomainError),
    Environment(crate::application::CodeEnvironmentUseCaseError),
    EnvironmentMissing,
    InitiativeMissing,
    Journal(CodexSessionStoreError),
    Runtime(CodexAppServerError),
    SessionMissing,
    SessionNotActive,
    Unavailable,
    Workspace(crate::application::WorkspaceUseCaseError<WorkspaceStoreError>),
}
