use std::path::{Path, PathBuf};

use super::{
    CodeEnvironmentService, CodexContextualService, CodexSessionService, ConversationService,
    FreeChatService, RuntimeDiagnosticsService, SystemStatusService, WorkspaceService,
};
use crate::infrastructure::{
    CodexAppServerGateway, CodexRuntime, RuntimeConfig, SqliteCodeEnvironmentStore,
    SqliteCodexSessionStore, SqliteConversationStore, SqliteExecutionStore, SqliteWorkspaceStore,
    WorkspaceStoreError,
};

/// Shared application dependencies constructed once during Tauri startup.
///
/// Commands only receive this composed state; they do not construct concrete
/// services, read configuration, or access infrastructure by themselves.
pub struct AppState {
    pub runtime_diagnostics: RuntimeDiagnosticsService<CodexRuntime>,
    pub system_status: SystemStatusService,
    pub workspace: WorkspaceService<SqliteWorkspaceStore>,
    pub code_environment: CodeEnvironmentService,
    pub codex_contextual: CodexContextualService,
    pub codex_session: CodexSessionService,
    pub conversations: ConversationService<SqliteConversationStore>,
    pub free_chat: FreeChatService<CodexAppServerGateway>,
    pub backup_directory: PathBuf,
}

impl AppState {
    pub fn with_database(database_path: impl AsRef<Path>) -> Result<Self, WorkspaceStoreError> {
        let config = RuntimeConfig::load();

        let backup_directory = database_path
            .as_ref()
            .parent()
            .map_or_else(|| PathBuf::from("backups"), |parent| parent.join("backups"));
        let worktree_root = backup_directory
            .parent()
            .map_or_else(|| PathBuf::from("worktrees"), |value| value.join("worktrees"));
        let codex_session = CodexSessionService::new(
            SqliteCodexSessionStore::open(&database_path)
                .map_err(|_| WorkspaceStoreError::LockUnavailable)?,
        );
        codex_session.recover_after_restart().map_err(|_| WorkspaceStoreError::LockUnavailable)?;
        let conversation_store = SqliteConversationStore::open(&database_path)
            .map_err(|_| WorkspaceStoreError::LockUnavailable)?;
        let free_chat_store = SqliteConversationStore::open(&database_path)
            .map_err(|_| WorkspaceStoreError::LockUnavailable)?;
        Ok(Self {
            runtime_diagnostics: RuntimeDiagnosticsService::new(CodexRuntime),
            system_status: SystemStatusService::new(config),
            workspace: WorkspaceService::new(SqliteWorkspaceStore::open(&database_path)?),
            code_environment: CodeEnvironmentService::new(
                SqliteCodeEnvironmentStore::open(&database_path)
                    .map_err(|_| WorkspaceStoreError::LockUnavailable)?,
                worktree_root,
            ),
            codex_contextual: CodexContextualService::new(
                SqliteExecutionStore::open(database_path.as_ref())
                    .map_err(|_| WorkspaceStoreError::LockUnavailable)?,
            ),
            codex_session,
            conversations: ConversationService::new(conversation_store),
            free_chat: FreeChatService::new(
                ConversationService::new(free_chat_store),
                CodexAppServerGateway::new(CodexAppServerGateway::default_executable()),
                backup_directory.join("free-chat-runtime"),
            ),
            backup_directory,
        })
    }

    #[must_use]
    pub fn new() -> Self {
        Self::with_database(":memory:").expect("in-memory Orbit database should be available")
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
