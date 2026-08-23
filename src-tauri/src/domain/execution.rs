use super::AgentRuntimeId;

/// Stable identifier for a locally persisted agent execution.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExecutionId(String);

impl ExecutionId {
    pub fn new(value: impl Into<String>) -> Result<Self, ExecutionDomainError> {
        let value = value.into();

        if value.trim().is_empty() || value.len() > 128 {
            return Err(ExecutionDomainError::InvalidExecutionId);
        }

        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Status that survives process termination and application restarts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionStatus {
    Running,
    Completed,
    Failed,
    Interrupted,
    RecoveryRequired,
}

/// Non-sensitive metadata required to safely recover an agent execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionMetadata {
    id: ExecutionId,
    runtime: AgentRuntimeId,
    status: ExecutionStatus,
    started_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}

impl ExecutionMetadata {
    #[must_use]
    pub const fn started(
        id: ExecutionId,
        runtime: AgentRuntimeId,
        started_at_epoch_millis: i64,
    ) -> Self {
        Self {
            id,
            runtime,
            status: ExecutionStatus::Running,
            started_at_epoch_millis,
            updated_at_epoch_millis: started_at_epoch_millis,
        }
    }

    #[must_use]
    pub const fn restore(
        id: ExecutionId,
        runtime: AgentRuntimeId,
        status: ExecutionStatus,
        started_at_epoch_millis: i64,
        updated_at_epoch_millis: i64,
    ) -> Self {
        Self { id, runtime, status, started_at_epoch_millis, updated_at_epoch_millis }
    }

    #[must_use]
    pub fn with_status(&self, status: ExecutionStatus, updated_at_epoch_millis: i64) -> Self {
        Self {
            id: self.id.clone(),
            runtime: self.runtime,
            status,
            started_at_epoch_millis: self.started_at_epoch_millis,
            updated_at_epoch_millis,
        }
    }

    #[must_use]
    pub fn recover_after_restart(&self, updated_at_epoch_millis: i64) -> Self {
        if self.status == ExecutionStatus::Running {
            self.with_status(ExecutionStatus::RecoveryRequired, updated_at_epoch_millis)
        } else {
            self.clone()
        }
    }

    #[must_use]
    pub const fn id(&self) -> &ExecutionId {
        &self.id
    }

    #[must_use]
    pub const fn runtime(&self) -> AgentRuntimeId {
        self.runtime
    }

    #[must_use]
    pub const fn status(&self) -> ExecutionStatus {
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionDomainError {
    InvalidExecutionId,
}

impl std::fmt::Display for ExecutionDomainError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("O identificador da execução é inválido.")
    }
}

impl std::error::Error for ExecutionDomainError {}

#[cfg(test)]
mod tests {
    use super::{ExecutionId, ExecutionMetadata, ExecutionStatus};
    use crate::domain::AgentRuntimeId;

    #[test]
    fn converts_only_running_executions_to_recovery_required() {
        let execution = ExecutionMetadata::started(
            ExecutionId::new("execution-1").expect("id should be valid"),
            AgentRuntimeId::Codex,
            100,
        );

        let recovered = execution.recover_after_restart(200);
        let completed =
            execution.with_status(ExecutionStatus::Completed, 150).recover_after_restart(200);

        assert_eq!(recovered.status(), ExecutionStatus::RecoveryRequired);
        assert_eq!(recovered.updated_at_epoch_millis(), 200);
        assert_eq!(completed.status(), ExecutionStatus::Completed);
    }
}
