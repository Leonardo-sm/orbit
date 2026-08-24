//! Port for a native-owned interactive agent session.
//!
//! The application layer owns the lifecycle. Provider protocols, process I/O,
//! and provider-specific identifiers stay in infrastructure.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeAccess {
    ReadOnly,
    WorkspaceWrite,
}

/// An opaque runtime thread identifier. It is a core-only persistence value
/// and must never be serialized in a WebView contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeThreadReference {
    id: String,
    access: RuntimeAccess,
}

impl RuntimeThreadReference {
    #[cfg(test)]
    pub(crate) fn new(value: String) -> Self {
        Self { id: value, access: RuntimeAccess::ReadOnly }
    }
    pub(crate) fn with_access(value: String, access: RuntimeAccess) -> Self {
        Self { id: value, access }
    }
    pub(crate) fn as_str(&self) -> &str {
        &self.id
    }
    pub(crate) const fn access(&self) -> RuntimeAccess {
        self.access
    }
}

/// Opaque provider turn identifier. It is never serialized to the WebView.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeTurnReference(String);

impl RuntimeTurnReference {
    pub(crate) fn new(value: String) -> Self {
        Self(value)
    }
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeTurnState {
    Completed,
    Failed,
    Interrupted,
}

/// Sanitized terminal result produced by a runtime. The provider protocol and
/// its identifiers stay behind this port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeTurnCompletion {
    pub state: RuntimeTurnState,
    pub response: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeTurnEvent {
    ReasoningSummaryDelta(String),
    ResponseDelta(String),
}

/// A long-lived interactive runtime connection.
pub trait InteractiveAgentSession {
    type Error: std::error::Error;

    fn initialize(&self) -> Result<(), Self::Error>;

    fn start_thread(&self, working_directory: &Path)
        -> Result<RuntimeThreadReference, Self::Error>;

    fn start_thread_with_access(
        &self,
        working_directory: &Path,
        _access: RuntimeAccess,
    ) -> Result<RuntimeThreadReference, Self::Error> {
        self.start_thread(working_directory)
    }

    fn start_turn(
        &self,
        thread: &RuntimeThreadReference,
        prompt: &str,
        model_id: &str,
    ) -> Result<RuntimeTurnReference, Self::Error>;

    fn interrupt_turn(
        &self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
    ) -> Result<(), Self::Error>;

    fn wait_for_turn(
        &self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
        on_event: &mut dyn FnMut(RuntimeTurnEvent),
    ) -> Result<RuntimeTurnCompletion, Self::Error>;

    fn close(&self) -> Result<(), Self::Error>;
}
