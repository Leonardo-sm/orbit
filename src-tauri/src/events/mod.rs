//! Normalized backend events emitted to the WebView.
//!
//! Integrations are normalized here so the frontend never parses process output
//! or provider-specific event formats.

mod code_environment;
mod codex_session;
mod execution;
mod free_chat;

pub use code_environment::{CodeEnvironmentChangedEvent, CODE_ENVIRONMENT_CHANGED_EVENT};
pub use codex_session::{normalize_codex_notification, CodexSessionEvent, CodexSessionEventKind};
pub use execution::{
    ExecutionActivity, ExecutionActivityPhase, ExecutionDiagnostic, ExecutionEvent,
    ExecutionEventKind,
};
pub use free_chat::{FreeChatEvent, FreeChatEventKind, FREE_CHAT_EVENT};
pub use workspace::{WorkspaceChangedEvent, WorkspaceEntityKind, WORKSPACE_CHANGED_EVENT};

mod workspace;
