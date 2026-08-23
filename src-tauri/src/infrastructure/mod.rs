//! Adapters for external and local capabilities.
//!
//! Examples include SQLite, filesystem access, Git, worktrees, child processes,
//! Codex, Jira, and secure credential storage.

mod code_environment_store;
mod codex_app_server;
mod codex_runtime;
mod codex_session_store;
mod codex_worker_events;
mod codex_worker_process;
mod conversation_store;
mod execution_store;
mod git_cli;
mod runtime_config;
mod workspace_store;

pub use code_environment_store::{CodeEnvironmentStoreError, SqliteCodeEnvironmentStore};
pub use codex_app_server::{
    CodexAppServerClient, CodexAppServerError, CodexAppServerGateway, CodexAppServerProcess,
    JsonRpcLineTransport,
};
pub use codex_runtime::CodexRuntime;
pub use codex_session_store::{CodexSessionStoreError, SqliteCodexSessionStore};
pub use codex_worker_events::{
    cancel_worker, collect_normalized_events, CodexJsonlError, CodexJsonlEventNormalizer,
    JsonlWorkerProcess,
};
pub use codex_worker_process::{
    CodexWorkerProcess, CodexWorkerProcessError, CodexWorkerProcessGateway, CodexWorkerRequest,
};
pub use conversation_store::{ConversationStoreError, SqliteConversationStore};
pub use execution_store::{ExecutionStoreError, SqliteExecutionStore};
pub use git_cli::{GitCli, GitCliError, GitInspection};
pub use runtime_config::RuntimeConfig;
pub use workspace_store::{SqliteWorkspaceStore, WorkspaceStoreError};
