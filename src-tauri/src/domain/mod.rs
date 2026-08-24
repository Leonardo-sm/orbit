//! Business entities, value objects, state transitions, and invariants.
//!
//! The domain must remain independent from Tauri, UI concerns, and concrete
//! infrastructure such as SQLite, Git, Jira, or Codex.

mod agent_runtime;
mod approval;
mod code_environment;
mod codex_session;
mod conversation;
mod execution;
mod system_status;
mod workspace;

pub use agent_runtime::{
    AgentRuntimeId, RuntimeAction, RuntimeAvailability, RuntimeCapabilities, RuntimeCapability,
    RuntimeStatus,
};
pub use approval::{
    ApprovalDecision, ApprovalDomainError, ApprovalEffect, ApprovalId, ApprovalRequest,
    ApprovalResolution,
};
pub use code_environment::{
    CodeChange, CodeEnvironment, CodeEnvironmentStatus, CodeRepository, WorkItem, WorkStatus,
    WorkType, WorktreeState,
};
pub use codex_session::{
    CodexSession, CodexSessionDomainError, CodexSessionId, CodexSessionStatus,
};
pub use conversation::{
    Conversation, ConversationDomainError, ConversationScope, Message, MessageAuthor,
};
pub use execution::{ExecutionDomainError, ExecutionId, ExecutionMetadata, ExecutionStatus};
pub use system_status::SystemStatus;
pub use workspace::{
    Artifact, Brief, Decision, Initiative, InitiativeStatus, LocalId, Project, ProjectStatus, Task,
    TaskPriority, TaskStatus, TimelineActor, TimelineEntry, WorkspaceDomainError,
};
