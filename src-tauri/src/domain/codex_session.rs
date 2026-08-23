use super::LocalId;

/// Orbit-owned identifier for a durable interactive Codex session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CodexSessionId(String);

impl CodexSessionId {
    pub fn new(value: impl Into<String>) -> Result<Self, CodexSessionDomainError> {
        let value = value.into();
        if value.trim().is_empty() || value.len() > 128 {
            return Err(CodexSessionDomainError::InvalidSessionId);
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexSessionStatus {
    Active,
    Completed,
    Failed,
    Interrupted,
    RecoveryRequired,
}

/// Durable, non-content metadata for one initiative-bound Codex session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexSession {
    id: CodexSessionId,
    initiative_id: LocalId,
    environment_id: LocalId,
    runtime_thread_id: String,
    status: CodexSessionStatus,
    started_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}

impl CodexSession {
    pub fn start(
        id: CodexSessionId,
        initiative_id: LocalId,
        environment_id: LocalId,
        runtime_thread_id: String,
        now: i64,
    ) -> Result<Self, CodexSessionDomainError> {
        if runtime_thread_id.trim().is_empty() || runtime_thread_id.len() > 512 {
            return Err(CodexSessionDomainError::InvalidRuntimeThreadId);
        }
        Ok(Self {
            id,
            initiative_id,
            environment_id,
            runtime_thread_id,
            status: CodexSessionStatus::Active,
            started_at_epoch_millis: now,
            updated_at_epoch_millis: now,
        })
    }

    #[must_use]
    pub const fn restore(
        id: CodexSessionId,
        initiative_id: LocalId,
        environment_id: LocalId,
        runtime_thread_id: String,
        status: CodexSessionStatus,
        started_at_epoch_millis: i64,
        updated_at_epoch_millis: i64,
    ) -> Self {
        Self {
            id,
            initiative_id,
            environment_id,
            runtime_thread_id,
            status,
            started_at_epoch_millis,
            updated_at_epoch_millis,
        }
    }

    #[must_use]
    pub fn with_status(&self, status: CodexSessionStatus, now: i64) -> Self {
        Self { status, updated_at_epoch_millis: now, ..self.clone() }
    }

    pub fn transition_to(
        &self,
        status: CodexSessionStatus,
        now: i64,
    ) -> Result<Self, CodexSessionDomainError> {
        let is_valid = matches!(
            (self.status, status),
            (CodexSessionStatus::Active, CodexSessionStatus::Completed)
                | (CodexSessionStatus::Active, CodexSessionStatus::Failed)
                | (CodexSessionStatus::Active, CodexSessionStatus::Interrupted)
        );
        if !is_valid {
            return Err(CodexSessionDomainError::InvalidTransition);
        }
        Ok(self.with_status(status, now))
    }

    #[must_use]
    pub fn recover_after_restart(&self, now: i64) -> Self {
        if self.status == CodexSessionStatus::Active {
            self.with_status(CodexSessionStatus::RecoveryRequired, now)
        } else {
            self.clone()
        }
    }

    #[must_use]
    pub const fn id(&self) -> &CodexSessionId {
        &self.id
    }
    #[must_use]
    pub const fn initiative_id(&self) -> &LocalId {
        &self.initiative_id
    }
    #[must_use]
    pub const fn environment_id(&self) -> &LocalId {
        &self.environment_id
    }
    #[must_use]
    pub const fn status(&self) -> CodexSessionStatus {
        self.status
    }
    #[must_use]
    pub const fn started_at_epoch_millis(&self) -> i64 {
        self.started_at_epoch_millis
    }
    #[must_use]
    pub const fn updated_at_epoch_millis(&self) -> i64 {
        self.updated_at_epoch_millis
    }
    pub(crate) fn runtime_thread_id(&self) -> &str {
        &self.runtime_thread_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexSessionDomainError {
    InvalidTransition,
    InvalidRuntimeThreadId,
    InvalidSessionId,
}

impl std::fmt::Display for CodexSessionDomainError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Os metadados da sessão Codex são inválidos.")
    }
}
impl std::error::Error for CodexSessionDomainError {}

#[cfg(test)]
mod tests {
    use super::{CodexSession, CodexSessionId, CodexSessionStatus};
    use crate::domain::LocalId;

    #[test]
    fn only_active_sessions_require_recovery_after_restart() {
        let session = CodexSession::start(
            CodexSessionId::new("codex-session-1").expect("valid session"),
            LocalId::new("initiative-1").expect("valid initiative"),
            LocalId::new("environment-1").expect("valid environment"),
            "runtime-thread".to_owned(),
            10,
        )
        .expect("valid session metadata");

        assert_eq!(
            session.recover_after_restart(20).status(),
            CodexSessionStatus::RecoveryRequired
        );
        assert_eq!(
            session
                .with_status(CodexSessionStatus::Interrupted, 15)
                .recover_after_restart(20)
                .status(),
            CodexSessionStatus::Interrupted
        );
    }

    #[test]
    fn rejects_invalid_session_transitions() {
        let session = CodexSession::start(
            CodexSessionId::new("codex-session-2").expect("valid session"),
            LocalId::new("initiative-2").expect("valid initiative"),
            LocalId::new("environment-2").expect("valid environment"),
            "runtime-thread".to_owned(),
            10,
        )
        .expect("valid session metadata")
        .transition_to(CodexSessionStatus::Completed, 20)
        .expect("active session can complete");

        assert!(session.transition_to(CodexSessionStatus::Active, 30).is_err());
    }
}
