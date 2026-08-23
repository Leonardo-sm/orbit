use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::{
    application::{AppState, CodexAnalysisResult, CodexContextualError},
    commands::contract::{CommandError, CommandResponse},
    domain::{ExecutionStatus, LocalId},
};

#[tauri::command]
pub fn run_codex_analysis(
    input: RunCodexAnalysisInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<CodexAnalysisDto>, CommandError> {
    let initiative_id = LocalId::new(input.initiative_id)
        .map_err(|_| CommandError::validation("Identificador de iniciativa inválido."))?;
    let result = state
        .codex_contextual
        .analyze(&initiative_id, &state.workspace, &state.code_environment)
        .map_err(codex_error)?;
    let _ = app.emit(
        "orbit://codex-analysis-finished",
        CodexAnalysisEvent {
            initiative_id: initiative_id.as_str().to_owned(),
            status: status(result.status),
        },
    );
    Ok(CommandResponse::success(result.into()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunCodexAnalysisInput {
    initiative_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodexAnalysisDto {
    execution_id: String,
    status: &'static str,
    activities: Vec<&'static str>,
}
impl From<CodexAnalysisResult> for CodexAnalysisDto {
    fn from(value: CodexAnalysisResult) -> Self {
        Self {
            execution_id: value.execution_id,
            status: status(value.status),
            activities: value.activities,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CodexAnalysisEvent {
    initiative_id: String,
    status: &'static str,
}

fn status(value: ExecutionStatus) -> &'static str {
    match value {
        ExecutionStatus::Running => "running",
        ExecutionStatus::Completed => "completed",
        ExecutionStatus::Failed => "failed",
        ExecutionStatus::Interrupted => "interrupted",
        ExecutionStatus::RecoveryRequired => "recovery_required",
    }
}
fn codex_error(value: CodexContextualError) -> CommandError {
    match value {
        CodexContextualError::Environment(_) => {
            CommandError::conflict("Crie uma worktree válida antes de iniciar a análise.")
        }
        CodexContextualError::Workspace(_) => {
            CommandError::not_found("A iniciativa não está disponível.")
        }
        CodexContextualError::Journal(_)
        | CodexContextualError::Worker(_)
        | CodexContextualError::Stream(_)
        | CodexContextualError::Unavailable => CommandError::unavailable(
            "A análise Codex não pôde ser concluída. Verifique a disponibilidade do runtime.",
        ),
    }
}
