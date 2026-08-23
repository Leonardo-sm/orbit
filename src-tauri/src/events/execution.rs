/// Stable events that describe a worker execution without leaking provider logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionEvent {
    kind: ExecutionEventKind,
}

impl ExecutionEvent {
    #[must_use]
    pub const fn new(kind: ExecutionEventKind) -> Self {
        Self { kind }
    }

    #[must_use]
    pub const fn kind(&self) -> &ExecutionEventKind {
        &self.kind
    }

    #[must_use]
    pub const fn is_terminal(&self) -> bool {
        matches!(self.kind, ExecutionEventKind::Completed | ExecutionEventKind::Failed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionEventKind {
    Created,
    Running,
    Activity(ExecutionActivity),
    Completed,
    Failed,
    Diagnostic(ExecutionDiagnostic),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionActivity {
    phase: ExecutionActivityPhase,
    kind: String,
}

impl ExecutionActivity {
    #[must_use]
    pub fn new(phase: ExecutionActivityPhase, kind: impl Into<String>) -> Self {
        Self { phase, kind: kind.into() }
    }

    #[must_use]
    pub const fn phase(&self) -> ExecutionActivityPhase {
        self.phase
    }

    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionActivityPhase {
    Started,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionDiagnostic {
    RuntimeUnavailable,
}
