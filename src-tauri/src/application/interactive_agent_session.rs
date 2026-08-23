//! Port for a native-owned interactive agent session.
//!
//! The application layer owns the lifecycle. Provider protocols, process I/O,
//! and provider-specific identifiers stay in infrastructure.

use std::path::Path;

/// An opaque runtime thread identifier. It is a core-only persistence value
/// and must never be serialized in a WebView contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeThreadReference(String);

impl RuntimeThreadReference {
    pub(crate) fn new(value: String) -> Self {
        Self(value)
    }
    pub(crate) fn as_str(&self) -> &str {
        &self.0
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

/// A long-lived interactive runtime connection.
///
/// All lifecycle operations remain inside the native owner.
pub trait InteractiveAgentSession {
    type Error: std::error::Error;

    fn initialize(&mut self) -> Result<(), Self::Error>;

    fn start_thread(
        &mut self,
        working_directory: &Path,
    ) -> Result<RuntimeThreadReference, Self::Error>;

    fn start_turn(
        &mut self,
        thread: &RuntimeThreadReference,
        prompt: &str,
    ) -> Result<RuntimeTurnReference, Self::Error>;

    fn interrupt_turn(
        &mut self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
    ) -> Result<(), Self::Error>;

    fn wait_for_turn(
        &mut self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
    ) -> Result<RuntimeTurnCompletion, Self::Error>;

    fn close(&mut self) -> Result<(), Self::Error>;
}
