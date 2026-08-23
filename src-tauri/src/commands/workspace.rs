use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::{
    application::{AppState, WorkspaceUseCaseError},
    commands::contract::{CommandError, CommandResponse},
    domain::{
        Artifact, Brief, Decision, Initiative, InitiativeStatus, LocalId, Project, Task,
        TaskPriority, TaskStatus, TimelineActor, TimelineEntry, WorkspaceDomainError,
    },
    events::{WorkspaceChangedEvent, WorkspaceEntityKind, WORKSPACE_CHANGED_EVENT},
    infrastructure::WorkspaceStoreError,
};

#[tauri::command]
pub fn create_project(
    input: CreateProjectInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<ProjectDto>, CommandError> {
    let project = state.workspace.create_project(input.name).map_err(workspace_error)?;
    emit_change(&app, WorkspaceEntityKind::Project, project.id().as_str(), None);
    Ok(CommandResponse::success(ProjectDto::from(project)))
}

#[tauri::command]
pub fn list_projects(
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<ProjectDto>>, CommandError> {
    state
        .workspace
        .list_active_projects()
        .map(|values| values.into_iter().map(ProjectDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn archive_project(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<ProjectDto>, CommandError> {
    let id = parse_id(id)?;
    let project = state.workspace.archive_project(&id).map_err(workspace_error)?;
    emit_change(&app, WorkspaceEntityKind::Project, project.id().as_str(), None);
    Ok(CommandResponse::success(ProjectDto::from(project)))
}

#[tauri::command]
pub fn create_initiative(
    input: CreateInitiativeInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<InitiativeDto>, CommandError> {
    let project_id = parse_id(input.project_id)?;
    let initiative = state
        .workspace
        .create_initiative(&project_id, input.title, input.objective)
        .map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Initiative,
        initiative.id().as_str(),
        Some(initiative.id().as_str()),
    );
    Ok(CommandResponse::success(InitiativeDto::from(initiative)))
}

#[tauri::command]
pub fn list_initiatives(
    project_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<InitiativeDto>>, CommandError> {
    let project_id = parse_id(project_id)?;
    state
        .workspace
        .list_initiatives(&project_id)
        .map(|values| values.into_iter().map(InitiativeDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn transition_initiative(
    input: InitiativeTransitionInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<InitiativeDto>, CommandError> {
    let id = parse_id(input.id)?;
    let initiative =
        state.workspace.transition_initiative(&id, input.status.into()).map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Initiative,
        initiative.id().as_str(),
        Some(initiative.id().as_str()),
    );
    Ok(CommandResponse::success(InitiativeDto::from(initiative)))
}

#[tauri::command]
pub fn create_task(
    input: CreateTaskInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<TaskDto>, CommandError> {
    let initiative_id = parse_id(input.initiative_id)?;
    let task = state
        .workspace
        .create_task(&initiative_id, input.title, input.priority.into())
        .map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Task,
        task.id().as_str(),
        Some(task.initiative_id().as_str()),
    );
    Ok(CommandResponse::success(TaskDto::from(task)))
}

#[tauri::command]
pub fn list_tasks(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<TaskDto>>, CommandError> {
    let initiative_id = parse_id(initiative_id)?;
    state
        .workspace
        .list_tasks(&initiative_id)
        .map(|values| values.into_iter().map(TaskDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn transition_task(
    input: TaskTransitionInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<TaskDto>, CommandError> {
    let id = parse_id(input.id)?;
    let task =
        state.workspace.transition_task(&id, input.status.into()).map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Task,
        task.id().as_str(),
        Some(task.initiative_id().as_str()),
    );
    Ok(CommandResponse::success(TaskDto::from(task)))
}

#[tauri::command]
pub fn list_timeline(
    input: TimelinePageInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<TimelineEntryDto>>, CommandError> {
    let initiative_id = parse_id(input.initiative_id)?;
    state
        .workspace
        .list_timeline(&initiative_id, input.offset, input.limit)
        .map(|values| values.into_iter().map(TimelineEntryDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn save_brief(
    input: SaveBriefInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<BriefDto>, CommandError> {
    let initiative_id = parse_id(input.initiative_id)?;
    let brief = Brief::create(
        initiative_id,
        input.scope,
        input.out_of_scope,
        input.acceptance_criteria,
        input.risks,
        current_epoch_millis(),
    )
    .map_err(|_| CommandError::validation("Revise os dados do brief."))?;
    let saved = state.workspace.save_brief(brief).map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Brief,
        saved.initiative_id().as_str(),
        Some(saved.initiative_id().as_str()),
    );
    Ok(CommandResponse::success(BriefDto::from(saved)))
}

#[tauri::command]
pub fn get_brief(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Option<BriefDto>>, CommandError> {
    let initiative_id = parse_id(initiative_id)?;
    state
        .workspace
        .get_brief(&initiative_id)
        .map(|value| value.map(BriefDto::from))
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn record_decision(
    input: RecordDecisionInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<DecisionDto>, CommandError> {
    let initiative_id = parse_id(input.initiative_id)?;
    let decision = state
        .workspace
        .record_decision(&initiative_id, input.summary, input.rationale)
        .map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Decision,
        decision.id().as_str(),
        Some(decision.initiative_id().as_str()),
    );
    Ok(CommandResponse::success(DecisionDto::from(decision)))
}

#[tauri::command]
pub fn list_decisions(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<DecisionDto>>, CommandError> {
    let initiative_id = parse_id(initiative_id)?;
    state
        .workspace
        .list_decisions(&initiative_id)
        .map(|values| values.into_iter().map(DecisionDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn record_artifact(
    input: RecordArtifactInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<ArtifactDto>, CommandError> {
    let initiative_id = parse_id(input.initiative_id)?;
    let artifact = state
        .workspace
        .record_artifact(&initiative_id, input.title, input.content)
        .map_err(workspace_error)?;
    emit_change(
        &app,
        WorkspaceEntityKind::Artifact,
        artifact.id().as_str(),
        Some(artifact.initiative_id().as_str()),
    );
    Ok(CommandResponse::success(ArtifactDto::from(artifact)))
}

#[tauri::command]
pub fn list_artifacts(
    initiative_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<ArtifactDto>>, CommandError> {
    let initiative_id = parse_id(initiative_id)?;
    state
        .workspace
        .list_artifacts(&initiative_id)
        .map(|values| values.into_iter().map(ArtifactDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn search_workspace(
    input: SearchWorkspaceInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<WorkspaceSearchItemDto>>, CommandError> {
    state
        .workspace
        .search(&input.query, input.offset, input.limit)
        .map(|items| items.into_iter().map(WorkspaceSearchItemDto::from).collect())
        .map(CommandResponse::success)
        .map_err(workspace_error)
}

#[tauri::command]
pub fn export_local_backup(
    state: State<'_, AppState>,
) -> Result<CommandResponse<BackupExportDto>, CommandError> {
    let filename = format!("orbit-{}.sqlite3", current_epoch_millis());
    let target = state.backup_directory.join(filename);
    state.workspace.export_backup(&target).map_err(workspace_error)?;
    Ok(CommandResponse::success(BackupExportDto {
        created_at_epoch_millis: current_epoch_millis(),
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    name: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInitiativeInput {
    project_id: String,
    title: String,
    objective: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    initiative_id: String,
    title: String,
    priority: TaskPriorityDto,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitiativeTransitionInput {
    id: String,
    status: InitiativeStatusDto,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskTransitionInput {
    id: String,
    status: TaskStatusDto,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePageInput {
    initiative_id: String,
    offset: u32,
    limit: u32,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveBriefInput {
    initiative_id: String,
    scope: String,
    out_of_scope: String,
    acceptance_criteria: String,
    risks: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordDecisionInput {
    initiative_id: String,
    summary: String,
    rationale: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordArtifactInput {
    initiative_id: String,
    title: String,
    content: String,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchWorkspaceInput {
    query: String,
    offset: u32,
    limit: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InitiativeStatusDto {
    Intake,
    Discovery,
    Planned,
    InProgress,
    InReview,
    Delivered,
    Blocked,
    Archived,
}
impl From<InitiativeStatusDto> for InitiativeStatus {
    fn from(value: InitiativeStatusDto) -> Self {
        match value {
            InitiativeStatusDto::Intake => Self::Intake,
            InitiativeStatusDto::Discovery => Self::Discovery,
            InitiativeStatusDto::Planned => Self::Planned,
            InitiativeStatusDto::InProgress => Self::InProgress,
            InitiativeStatusDto::InReview => Self::InReview,
            InitiativeStatusDto::Delivered => Self::Delivered,
            InitiativeStatusDto::Blocked => Self::Blocked,
            InitiativeStatusDto::Archived => Self::Archived,
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriorityDto {
    Low,
    Normal,
    High,
    Urgent,
}
impl From<TaskPriorityDto> for TaskPriority {
    fn from(value: TaskPriorityDto) -> Self {
        match value {
            TaskPriorityDto::Low => Self::Low,
            TaskPriorityDto::Normal => Self::Normal,
            TaskPriorityDto::High => Self::High,
            TaskPriorityDto::Urgent => Self::Urgent,
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatusDto {
    Todo,
    InProgress,
    Done,
    Cancelled,
}
impl From<TaskStatusDto> for TaskStatus {
    fn from(value: TaskStatusDto) -> Self {
        match value {
            TaskStatusDto::Todo => Self::Todo,
            TaskStatusDto::InProgress => Self::InProgress,
            TaskStatusDto::Done => Self::Done,
            TaskStatusDto::Cancelled => Self::Cancelled,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    id: String,
    name: String,
    status: &'static str,
    updated_at_epoch_millis: i64,
}
impl From<Project> for ProjectDto {
    fn from(value: Project) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            name: value.name().to_owned(),
            status: project_status(value.status()),
            updated_at_epoch_millis: value.updated_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitiativeDto {
    id: String,
    project_id: String,
    title: String,
    objective: String,
    status: &'static str,
    updated_at_epoch_millis: i64,
}
impl From<Initiative> for InitiativeDto {
    fn from(value: Initiative) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            project_id: value.project_id().as_str().to_owned(),
            title: value.title().to_owned(),
            objective: value.objective().to_owned(),
            status: initiative_status(value.status()),
            updated_at_epoch_millis: value.updated_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    id: String,
    initiative_id: String,
    title: String,
    status: &'static str,
    priority: &'static str,
    updated_at_epoch_millis: i64,
}
impl From<Task> for TaskDto {
    fn from(value: Task) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            initiative_id: value.initiative_id().as_str().to_owned(),
            title: value.title().to_owned(),
            status: task_status(value.status()),
            priority: task_priority(value.priority()),
            updated_at_epoch_millis: value.updated_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineEntryDto {
    id: String,
    initiative_id: String,
    actor: &'static str,
    action: String,
    occurred_at_epoch_millis: i64,
}
impl From<TimelineEntry> for TimelineEntryDto {
    fn from(value: TimelineEntry) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            initiative_id: value.initiative_id().as_str().to_owned(),
            actor: actor(value.actor()),
            action: value.action().to_owned(),
            occurred_at_epoch_millis: value.occurred_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BriefDto {
    initiative_id: String,
    scope: String,
    out_of_scope: String,
    acceptance_criteria: String,
    risks: String,
    updated_at_epoch_millis: i64,
}
impl From<Brief> for BriefDto {
    fn from(value: Brief) -> Self {
        Self {
            initiative_id: value.initiative_id().as_str().to_owned(),
            scope: value.scope().to_owned(),
            out_of_scope: value.out_of_scope().to_owned(),
            acceptance_criteria: value.acceptance_criteria().to_owned(),
            risks: value.risks().to_owned(),
            updated_at_epoch_millis: value.updated_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionDto {
    id: String,
    initiative_id: String,
    summary: String,
    rationale: String,
    decided_at_epoch_millis: i64,
}
impl From<Decision> for DecisionDto {
    fn from(value: Decision) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            initiative_id: value.initiative_id().as_str().to_owned(),
            summary: value.summary().to_owned(),
            rationale: value.rationale().to_owned(),
            decided_at_epoch_millis: value.decided_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactDto {
    id: String,
    initiative_id: String,
    title: String,
    content: String,
    created_at_epoch_millis: i64,
}
impl From<Artifact> for ArtifactDto {
    fn from(value: Artifact) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            initiative_id: value.initiative_id().as_str().to_owned(),
            title: value.title().to_owned(),
            content: value.content().to_owned(),
            created_at_epoch_millis: value.created_at_epoch_millis(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSearchItemDto {
    id: String,
    kind: &'static str,
    title: String,
    detail: String,
}
impl From<crate::application::WorkspaceSearchItem> for WorkspaceSearchItemDto {
    fn from(value: crate::application::WorkspaceSearchItem) -> Self {
        Self {
            id: value.id,
            kind: match value.kind {
                crate::application::WorkspaceSearchKind::Project => "project",
                crate::application::WorkspaceSearchKind::Initiative => "initiative",
                crate::application::WorkspaceSearchKind::Task => "task",
                crate::application::WorkspaceSearchKind::Decision => "decision",
                crate::application::WorkspaceSearchKind::Artifact => "artifact",
            },
            title: value.title,
            detail: value.detail,
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupExportDto {
    created_at_epoch_millis: i64,
}

fn parse_id(value: String) -> Result<LocalId, CommandError> {
    LocalId::new(value)
        .map_err(|_| CommandError::validation("O identificador informado é inválido."))
}
fn workspace_error(value: WorkspaceUseCaseError<WorkspaceStoreError>) -> CommandError {
    match value {
        WorkspaceUseCaseError::Domain(WorkspaceDomainError::InvalidText(_))
        | WorkspaceUseCaseError::Domain(WorkspaceDomainError::InvalidIdentifier) => {
            CommandError::validation("Revise os dados informados.")
        }
        WorkspaceUseCaseError::Domain(WorkspaceDomainError::InvalidInitiativeTransition)
        | WorkspaceUseCaseError::Domain(WorkspaceDomainError::InvalidTaskTransition)
        | WorkspaceUseCaseError::ProjectArchived
        | WorkspaceUseCaseError::InitiativeClosed => {
            CommandError::conflict("Essa alteração não é permitida no estado atual.")
        }
        WorkspaceUseCaseError::ProjectNotFound
        | WorkspaceUseCaseError::InitiativeNotFound
        | WorkspaceUseCaseError::TaskNotFound => {
            CommandError::not_found("O item solicitado não existe mais.")
        }
        WorkspaceUseCaseError::Repository(_) => {
            CommandError::unavailable("Não foi possível acessar os dados locais do Orbit.")
        }
    }
}
fn project_status(value: crate::domain::ProjectStatus) -> &'static str {
    match value {
        crate::domain::ProjectStatus::Active => "active",
        crate::domain::ProjectStatus::Archived => "archived",
    }
}
fn initiative_status(value: InitiativeStatus) -> &'static str {
    match value {
        InitiativeStatus::Intake => "intake",
        InitiativeStatus::Discovery => "discovery",
        InitiativeStatus::Planned => "planned",
        InitiativeStatus::InProgress => "in_progress",
        InitiativeStatus::InReview => "in_review",
        InitiativeStatus::Delivered => "delivered",
        InitiativeStatus::Blocked => "blocked",
        InitiativeStatus::Archived => "archived",
    }
}
fn task_status(value: TaskStatus) -> &'static str {
    match value {
        TaskStatus::Todo => "todo",
        TaskStatus::InProgress => "in_progress",
        TaskStatus::Done => "done",
        TaskStatus::Cancelled => "cancelled",
    }
}
fn task_priority(value: TaskPriority) -> &'static str {
    match value {
        TaskPriority::Low => "low",
        TaskPriority::Normal => "normal",
        TaskPriority::High => "high",
        TaskPriority::Urgent => "urgent",
    }
}
fn actor(value: TimelineActor) -> &'static str {
    match value {
        TimelineActor::Human => "human",
        TimelineActor::Agent => "agent",
        TimelineActor::Integration => "integration",
    }
}
fn current_epoch_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as i64)
}

fn emit_change(
    app: &AppHandle,
    entity: WorkspaceEntityKind,
    id: &str,
    initiative_id: Option<&str>,
) {
    let _ = app.emit(
        WORKSPACE_CHANGED_EVENT,
        WorkspaceChangedEvent {
            entity,
            id: id.to_owned(),
            initiative_id: initiative_id.map(str::to_owned),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_identifier_is_a_safe_validation_error() {
        let error = parse_id(" ".to_owned()).unwrap_err();
        assert!(matches!(error.code, crate::commands::contract::ErrorCode::Validation));
        assert!(!error.retryable);
    }
}
