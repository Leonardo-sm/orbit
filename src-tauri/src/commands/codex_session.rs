use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    application::{AppState, CodexSessionSummary, CodexSessionUseCaseError},
    commands::contract::{CommandError, CommandResponse},
    domain::{CodexSessionStatus, LocalId},
};

/// Starts a native-owned interactive session for the initiative's active worktree.
#[tauri::command]
pub fn start_codex_session(
    input: StartCodexSessionInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<CodexSessionDto>, CommandError> {
    let initiative_id = id(input.initiative_id)?;
    state
        .codex_session
        .start(&initiative_id, &state.workspace, &state.code_environment)
        .map(CodexSessionDto::from)
        .map(CommandResponse::success)
        .map_err(error)
}

/// Returns safe session metadata. Provider IDs and filesystem locations remain native-only.
#[tauri::command]
pub fn get_codex_session(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Option<CodexSessionDto>>, CommandError> {
    let initiative_id = id(initiative_id)?;
    state
        .codex_session
        .session(&initiative_id)
        .map(|session| session.map(CodexSessionDto::from))
        .map(CommandResponse::success)
        .map_err(error)
}

/// Cancels a session through its Rust owner. The WebView never terminates a
/// process directly.
#[tauri::command]
pub fn cancel_codex_session(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<CodexSessionDto>, CommandError> {
    let initiative_id = id(initiative_id)?;
    state
        .codex_session
        .cancel(&initiative_id)
        .map(CodexSessionDto::from)
        .map(CommandResponse::success)
        .map_err(error)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartCodexSessionInput {
    initiative_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodexSessionDto {
    id: String,
    initiative_id: String,
    environment_id: String,
    status: &'static str,
    started_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}

impl From<CodexSessionSummary> for CodexSessionDto {
    fn from(value: CodexSessionSummary) -> Self {
        Self {
            id: value.id,
            initiative_id: value.initiative_id,
            environment_id: value.environment_id,
            status: status(value.status),
            started_at_epoch_millis: value.started_at_epoch_millis,
            updated_at_epoch_millis: value.updated_at_epoch_millis,
        }
    }
}

fn id(value: String) -> Result<LocalId, CommandError> {
    LocalId::new(value)
        .map_err(|_| CommandError::validation("Identificador de iniciativa inválido."))
}
const fn status(value: CodexSessionStatus) -> &'static str {
    match value {
        CodexSessionStatus::Active => "active",
        CodexSessionStatus::Completed => "completed",
        CodexSessionStatus::Failed => "failed",
        CodexSessionStatus::Interrupted => "interrupted",
        CodexSessionStatus::RecoveryRequired => "recovery_required",
    }
}
fn error(value: CodexSessionUseCaseError) -> CommandError {
    match value {
        CodexSessionUseCaseError::InitiativeMissing
        | CodexSessionUseCaseError::EnvironmentMissing => CommandError::not_found(
            "Crie uma iniciativa e uma worktree válida antes de iniciar a sessão.",
        ),
        CodexSessionUseCaseError::ActiveSessionExists => {
            CommandError::conflict("Já existe uma sessão Codex ativa para esta iniciativa.")
        }
        CodexSessionUseCaseError::SessionMissing => {
            CommandError::not_found("Não existe uma sessão Codex para esta iniciativa.")
        }
        CodexSessionUseCaseError::SessionNotActive => {
            CommandError::conflict("Esta sessão Codex não está ativa.")
        }
        CodexSessionUseCaseError::Domain(_) => {
            CommandError::validation("Os dados da sessão são inválidos.")
        }
        CodexSessionUseCaseError::Environment(_) | CodexSessionUseCaseError::Workspace(_) => {
            CommandError::conflict("A iniciativa não possui um ambiente de código válido.")
        }
        CodexSessionUseCaseError::Journal(_)
        | CodexSessionUseCaseError::Runtime(_)
        | CodexSessionUseCaseError::Unavailable => {
            CommandError::unavailable("Não foi possível iniciar a sessão Codex agora.")
        }
    }
}
