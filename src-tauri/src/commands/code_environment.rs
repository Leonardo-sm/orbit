use crate::{
    application::{
        AppState, ChangePreview, CodeEnvironmentUseCaseError, EnvironmentSummary, RepositorySummary,
    },
    commands::contract::{CommandError, CommandResponse},
    domain::LocalId,
    events::{CodeEnvironmentChangedEvent, CODE_ENVIRONMENT_CHANGED_EVENT},
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub fn connect_code_repository(
    input: ConnectRepositoryInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<RepositoryDto>, CommandError> {
    let project_id = id(input.project_id)?;
    let result = state
        .code_environment
        .connect_repository(&project_id, &PathBuf::from(input.repository_path))
        .map_err(error)?;
    emit(&app, project_id.as_str(), "repository_connected");
    Ok(CommandResponse::success(result.into()))
}
#[tauri::command]
pub fn get_code_repository(
    project_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Option<RepositoryDto>>, CommandError> {
    let project_id = id(project_id)?;
    state
        .code_environment
        .repository(&project_id)
        .map(|value| value.map(Into::into))
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn get_code_environment(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Option<EnvironmentDto>>, CommandError> {
    let initiative_id = id(initiative_id)?;
    state
        .code_environment
        .environment(&initiative_id)
        .map(|value| value.map(Into::into))
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn preview_worktree_creation(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<PreviewDto>, CommandError> {
    let initiative_id = id(initiative_id)?;
    state
        .code_environment
        .preview_create(&initiative_id)
        .map(Into::into)
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn preview_worktree_removal(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<PreviewDto>, CommandError> {
    let initiative_id = id(initiative_id)?;
    state
        .code_environment
        .preview_remove(&initiative_id)
        .map(Into::into)
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn confirm_worktree_preview(
    input: ConfirmPreviewInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<Option<EnvironmentDto>>, CommandError> {
    let result = state.code_environment.confirm_preview(&input.preview_id).map_err(error)?;
    emit(&app, &input.initiative_id, "worktree_changed");
    Ok(CommandResponse::success(result.map(Into::into)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectRepositoryInput {
    project_id: String,
    repository_path: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmPreviewInput {
    preview_id: String,
    initiative_id: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryDto {
    id: String,
    name: String,
    branch: String,
    state: &'static str,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentDto {
    id: String,
    initiative_id: String,
    repository_name: String,
    branch: String,
    state: &'static str,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewDto {
    id: String,
    action: &'static str,
    branch: String,
    repository_name: String,
    expires_at_epoch_millis: i64,
    state: &'static str,
}
impl From<RepositorySummary> for RepositoryDto {
    fn from(v: RepositorySummary) -> Self {
        Self { id: v.id, name: v.name, branch: v.branch, state: worktree_state(v.state) }
    }
}
impl From<EnvironmentSummary> for EnvironmentDto {
    fn from(v: EnvironmentSummary) -> Self {
        Self {
            id: v.id,
            initiative_id: v.initiative_id,
            repository_name: v.repository_name,
            branch: v.branch,
            state: worktree_state(v.state),
        }
    }
}
impl From<ChangePreview> for PreviewDto {
    fn from(v: ChangePreview) -> Self {
        Self {
            id: v.id,
            action: v.action,
            branch: v.branch,
            repository_name: v.repository_name,
            expires_at_epoch_millis: v.expires_at_epoch_millis,
            state: worktree_state(v.state),
        }
    }
}
fn id(value: String) -> Result<LocalId, CommandError> {
    LocalId::new(value).map_err(|_| CommandError::validation("Identificador inválido."))
}
fn worktree_state(value: crate::domain::WorktreeState) -> &'static str {
    match value {
        crate::domain::WorktreeState::Clean => "clean",
        crate::domain::WorktreeState::Dirty => "dirty",
        crate::domain::WorktreeState::Missing => "missing",
    }
}
fn error(value: CodeEnvironmentUseCaseError) -> CommandError {
    match value {
        CodeEnvironmentUseCaseError::RepositoryMissing
        | CodeEnvironmentUseCaseError::EnvironmentMissing
        | CodeEnvironmentUseCaseError::PreviewMissing => {
            CommandError::not_found("O ambiente solicitado não está disponível.")
        }
        CodeEnvironmentUseCaseError::EnvironmentExists
        | CodeEnvironmentUseCaseError::BranchExists
        | CodeEnvironmentUseCaseError::TargetExists
        | CodeEnvironmentUseCaseError::PreviewExpired
        | CodeEnvironmentUseCaseError::RemovalBlocked => CommandError::conflict(
            "A operação não pode ser concluída no estado atual do repositório.",
        ),
        CodeEnvironmentUseCaseError::Domain(_) => {
            CommandError::validation("Revise os dados do ambiente de código.")
        }
        _ => CommandError::unavailable("Não foi possível executar a operação Git agora."),
    }
}
fn emit(app: &AppHandle, initiative_id: &str, action: &'static str) {
    let _ = app.emit(
        CODE_ENVIRONMENT_CHANGED_EVENT,
        CodeEnvironmentChangedEvent { initiative_id: initiative_id.to_owned(), action },
    );
}
