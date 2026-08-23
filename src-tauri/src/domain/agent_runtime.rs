/// Stable identifier for an agent runtime supported by Orbit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentRuntimeId {
    Codex,
}

/// Availability state reported without exposing process details to the WebView.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeStatus {
    Available,
    Degraded,
    Unavailable,
}

/// Product capabilities exposed by a runtime adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeCapability {
    InteractiveSession,
    Worker,
    Approval,
    Resume,
}

/// Safe actions that the backend may offer to recover from a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeAction {
    RetryDiagnostics,
    StartNewExecution,
}

/// Availability of each runtime capability, independently of the CLI itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeCapabilities {
    interactive_session: bool,
    worker: bool,
    approval: bool,
    resume: bool,
}

impl RuntimeCapabilities {
    #[must_use]
    pub const fn all_available() -> Self {
        Self { interactive_session: true, worker: true, approval: true, resume: true }
    }

    #[must_use]
    pub const fn unavailable() -> Self {
        Self { interactive_session: false, worker: false, approval: false, resume: false }
    }

    #[must_use]
    pub const fn detected(interactive_session: bool, worker: bool) -> Self {
        Self { interactive_session, worker, approval: false, resume: false }
    }

    #[must_use]
    pub const fn is_available(&self, capability: RuntimeCapability) -> bool {
        match capability {
            RuntimeCapability::InteractiveSession => self.interactive_session,
            RuntimeCapability::Worker => self.worker,
            RuntimeCapability::Approval => self.approval,
            RuntimeCapability::Resume => self.resume,
        }
    }
}

/// Version-safe diagnostic information for a runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeAvailability {
    runtime: AgentRuntimeId,
    status: RuntimeStatus,
    version: Option<String>,
    message: String,
    capabilities: RuntimeCapabilities,
}

impl RuntimeAvailability {
    #[must_use]
    pub fn available(runtime: AgentRuntimeId, version: impl Into<String>) -> Self {
        Self {
            runtime,
            status: RuntimeStatus::Available,
            version: Some(version.into()),
            message: "Runtime disponível.".to_owned(),
            capabilities: RuntimeCapabilities::all_available(),
        }
    }

    #[must_use]
    pub fn degraded(
        runtime: AgentRuntimeId,
        version: impl Into<String>,
        capabilities: RuntimeCapabilities,
        message: impl Into<String>,
    ) -> Self {
        Self {
            runtime,
            status: RuntimeStatus::Degraded,
            version: Some(version.into()),
            message: message.into(),
            capabilities,
        }
    }

    #[must_use]
    pub fn unavailable(runtime: AgentRuntimeId, message: impl Into<String>) -> Self {
        Self {
            runtime,
            status: RuntimeStatus::Unavailable,
            version: None,
            message: message.into(),
            capabilities: RuntimeCapabilities::unavailable(),
        }
    }

    #[must_use]
    pub const fn runtime(&self) -> AgentRuntimeId {
        self.runtime
    }

    #[must_use]
    pub const fn status(&self) -> RuntimeStatus {
        self.status
    }

    #[must_use]
    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub const fn capabilities(&self) -> RuntimeCapabilities {
        self.capabilities
    }

    #[must_use]
    pub fn allowed_actions(&self) -> Vec<RuntimeAction> {
        let mut actions = Vec::new();

        if self.status != RuntimeStatus::Available {
            actions.push(RuntimeAction::RetryDiagnostics);
        }

        if self.capabilities.is_available(RuntimeCapability::Worker) {
            actions.push(RuntimeAction::StartNewExecution);
        }

        actions
    }
}
