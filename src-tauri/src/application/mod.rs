//! Application use cases and orchestration.
//!
//! This layer coordinates domain rules and infrastructure ports. It must not
//! contain Tauri command handlers or UI-specific data shaping.

mod agent_runtime;
mod app_state;
mod code_environment;
mod codex_contextual;
mod codex_interactive;
mod codex_session;
mod conversation;
mod execution_recovery;
mod free_chat;
mod interactive_agent_session;
mod system_status;
mod workspace;

pub use agent_runtime::{AgentRuntime, RuntimeDiagnosticsService};
pub use app_state::AppState;
pub use code_environment::{
    ChangePreview, CodeChangePreview, CodeChangeSummary, CodeEnvironmentService,
    CodeEnvironmentUseCaseError, EnvironmentSummary, RepositoryImportPreview, RepositorySummary,
    WorkSummary, WorktreeContextSummary,
};
pub use codex_contextual::{CodexAnalysisResult, CodexContextualError, CodexContextualService};
pub use codex_interactive::CodexInteractiveService;
pub use codex_session::{
    CodexSessionRepository, CodexSessionService, CodexSessionSummary, CodexSessionUseCaseError,
};
pub use conversation::{
    ConversationRepository, ConversationService, ConversationUseCaseError,
    DeleteConversationPreview,
};
pub use execution_recovery::{ExecutionMetadataRepository, ExecutionRecoveryService};
pub use free_chat::{
    FreeChatService, FreeChatSessionFactory, FreeChatTurn, FreeChatTurnStatus, FreeChatUseCaseError,
};
pub use interactive_agent_session::{
    InteractiveAgentSession, RuntimeAccess, RuntimeThreadReference, RuntimeTurnCompletion,
    RuntimeTurnEvent, RuntimeTurnReference, RuntimeTurnState,
};
pub use system_status::SystemStatusService;
pub use workspace::{
    WorkspaceRepository, WorkspaceSearchItem, WorkspaceSearchKind, WorkspaceService,
    WorkspaceUseCaseError,
};
