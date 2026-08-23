//! Tauri command boundary.
//!
//! Commands are transport adapters only. They call application use cases and
//! never hold business rules, integration logic, or persistence details.

pub mod code_environment;
pub mod codex_contextual;
pub mod codex_session;
mod contract;
pub mod conversation;
pub mod runtime;
pub mod system;
pub mod workspace;
