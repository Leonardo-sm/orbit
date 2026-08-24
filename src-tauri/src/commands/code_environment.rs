use crate::infrastructure::ConversationStoreError;
use crate::{
    application::{
        AppState, ChangePreview, CodeChangePreview, CodeChangeSummary, CodeEnvironmentUseCaseError,
        ConversationUseCaseError, EnvironmentSummary, FreeChatTurn, FreeChatTurnStatus,
        FreeChatUseCaseError, RepositoryImportPreview, RepositorySummary, RuntimeTurnEvent,
        WorkSummary,
    },
    commands::contract::{CommandError, CommandResponse},
    domain::{Conversation, LocalId, Message, MessageAuthor, WorkStatus, WorkType},
    events::{
        CodeEnvironmentChangedEvent, FreeChatEvent, FreeChatEventKind,
        CODE_ENVIRONMENT_CHANGED_EVENT, FREE_CHAT_EVENT,
    },
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{ipc::Channel, AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command(async)]
pub fn preview_repository_import(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<Option<RepositoryImportPreviewDto>>, CommandError> {
    let Some(selected) = app.dialog().file().blocking_pick_folder() else {
        return Ok(CommandResponse::success(None));
    };
    let path = selected
        .into_path()
        .map_err(|_| CommandError::validation("Selecione uma pasta local válida."))?;
    state
        .code_environment
        .preview_repository_import(&path)
        .map(RepositoryImportPreviewDto::from)
        .map(Some)
        .map(CommandResponse::success)
        .map_err(error)
}

#[tauri::command]
pub fn confirm_repository_import(
    input: ConfirmRepositoryImportInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<RepositoryDto>, CommandError> {
    let project =
        state.code_environment.confirm_repository_import(&input.preview_id).map_err(error)?;
    emit(&app, &project.id, "project_imported");
    Ok(CommandResponse::success(project.into()))
}

#[tauri::command]
pub fn list_code_repositories(
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<RepositoryDto>>, CommandError> {
    state
        .code_environment
        .repositories()
        .map(|items| items.into_iter().map(RepositoryDto::from).collect())
        .map(CommandResponse::success)
        .map_err(error)
}

#[tauri::command]
pub fn list_code_work(
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<WorkDto>>, CommandError> {
    state
        .code_environment
        .works()
        .map(|items| items.into_iter().map(WorkDto::from).collect())
        .map(CommandResponse::success)
        .map_err(error)
}

#[tauri::command]
pub fn create_code_work(
    input: CreateWorkInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<WorkDto>, CommandError> {
    let project_ids = input.project_ids.into_iter().map(id).collect::<Result<Vec<_>, _>>()?;
    let work_type = match input.work_type.as_str() {
        "feature" => WorkType::Feature,
        "bug" => WorkType::Bug,
        "refactor" => WorkType::Refactor,
        "chore" => WorkType::Chore,
        _ => return Err(CommandError::validation("Selecione um tipo de Work válido.")),
    };
    let work = state
        .code_environment
        .create_work(&input.title, &input.objective, work_type, project_ids)
        .map_err(error)?;
    emit(&app, &work.id, "work_created");
    Ok(CommandResponse::success(work.into()))
}

#[tauri::command]
pub fn open_work_conversation(
    input: OpenWorkConversationInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<RepositoryConversationDto>, CommandError> {
    let work_id = id(input.work_id)?;
    let work = state.code_environment.work_by_id(&work_id).map_err(error)?;
    let conversation = if let Some(conversation_id) =
        state.code_environment.work_conversation(&work_id).map_err(error)?
    {
        state
            .conversations
            .open(&conversation_id)
            .map_err(conversation_error)?
            .ok_or_else(|| CommandError::not_found("O chat central de Work não existe mais."))?
    } else {
        let conversation = state
            .conversations
            .create_free(format!("{} · Work", work.title), input.model_id)
            .map_err(conversation_error)?;
        state
            .code_environment
            .bind_work_conversation(conversation.id(), &work_id)
            .map_err(error)?;
        conversation
    };
    Ok(CommandResponse::success(RepositoryConversationDto::new(
        conversation,
        work_id.as_str().to_owned(),
        "work",
    )))
}

#[tauri::command]
pub fn list_work_conversation_messages(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<RepositoryMessageDto>>, CommandError> {
    let conversation_id = id(conversation_id)?;
    state.code_environment.conversation_work(&conversation_id).map_err(error)?;
    state
        .conversations
        .messages(&conversation_id)
        .map(|items| items.into_iter().map(RepositoryMessageDto::from).collect())
        .map(CommandResponse::success)
        .map_err(conversation_error)
}

#[tauri::command(async)]
pub fn send_work_chat_message(
    input: SendRepositoryChatMessageInput,
    on_event: Channel<FreeChatEvent>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<RepositoryChatTurnDto>, CommandError> {
    let conversation_id = id(input.conversation_id)?;
    state.code_environment.conversation_work(&conversation_id).map_err(error)?;
    send_chat_event(&on_event, conversation_id.as_str(), FreeChatEventKind::Started, None);
    let result = state.free_chat.send(&conversation_id, input.content, |event| match event {
        RuntimeTurnEvent::ReasoningSummaryDelta(delta) => send_chat_event(
            &on_event,
            conversation_id.as_str(),
            FreeChatEventKind::ReasoningDelta,
            Some(delta),
        ),
        RuntimeTurnEvent::ResponseDelta(delta) => send_chat_event(
            &on_event,
            conversation_id.as_str(),
            FreeChatEventKind::AnswerDelta,
            Some(delta),
        ),
    });
    match result {
        Ok(turn) => {
            let kind = match turn.status {
                FreeChatTurnStatus::Completed => FreeChatEventKind::Completed,
                FreeChatTurnStatus::Interrupted => FreeChatEventKind::Interrupted,
            };
            send_chat_event(&on_event, conversation_id.as_str(), kind, None);
            emit_chat_event(&app, conversation_id.as_str(), kind);
            Ok(CommandResponse::success(turn.into()))
        }
        Err(value) => {
            send_chat_event(&on_event, conversation_id.as_str(), FreeChatEventKind::Failed, None);
            Err(repository_chat_error(value))
        }
    }
}

#[tauri::command]
pub fn interrupt_work_chat(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<RepositoryChatRuntimeDto>, CommandError> {
    let conversation_id = id(conversation_id)?;
    state.code_environment.conversation_work(&conversation_id).map_err(error)?;
    state.free_chat.interrupt(&conversation_id).map_err(repository_chat_error)?;
    Ok(CommandResponse::success(RepositoryChatRuntimeDto { status: "interrupt_requested" }))
}

#[tauri::command]
pub fn list_project_worktrees(
    project_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<CodeChangeDto>>, CommandError> {
    let project_id = id(project_id)?;
    state
        .code_environment
        .changes(&project_id)
        .map(|items| items.into_iter().map(CodeChangeDto::from).collect())
        .map(CommandResponse::success)
        .map_err(error)
}

#[tauri::command]
pub fn preview_project_worktree(
    input: PreviewProjectWorktreeInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<CodeChangePreviewDto>, CommandError> {
    let project_id = id(input.project_id)?;
    state
        .code_environment
        .preview_code_change(&project_id, &input.title, &input.branch)
        .map(CodeChangePreviewDto::from)
        .map(CommandResponse::success)
        .map_err(error)
}

#[tauri::command]
pub fn confirm_project_worktree(
    input: ConfirmProjectWorktreeInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<CodeChangeDto>, CommandError> {
    let change = state.code_environment.confirm_code_change(&input.preview_id).map_err(error)?;
    emit(&app, &change.project_id, "worktree_created");
    Ok(CommandResponse::success(change.into()))
}

#[tauri::command]
pub fn open_repository_conversation(
    input: OpenRepositoryConversationInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<RepositoryConversationDto>, CommandError> {
    let repository_id = id(input.repository_id)?;
    let repository = state.code_environment.repository_by_id(&repository_id).map_err(error)?;
    let conversation = if let Some(conversation_id) =
        state.code_environment.repository_conversation(&repository_id).map_err(error)?
    {
        state
            .conversations
            .open(&conversation_id)
            .map_err(conversation_error)?
            .ok_or_else(|| CommandError::not_found("O chat do repositório não existe mais."))?
    } else {
        let conversation = state
            .conversations
            .create_free(format!("{} · principal", repository.name), input.model_id)
            .map_err(conversation_error)?;
        state
            .code_environment
            .bind_repository_conversation(conversation.id(), &repository_id)
            .map_err(error)?;
        conversation
    };
    Ok(CommandResponse::success(RepositoryConversationDto::new(
        conversation,
        repository_id.as_str().to_owned(),
        "repository",
    )))
}

#[tauri::command]
pub fn list_repository_conversation_messages(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<RepositoryMessageDto>>, CommandError> {
    let conversation_id = id(conversation_id)?;
    state.code_environment.conversation_repository(&conversation_id).map_err(error)?;
    state
        .conversations
        .messages(&conversation_id)
        .map(|items| items.into_iter().map(RepositoryMessageDto::from).collect())
        .map(CommandResponse::success)
        .map_err(conversation_error)
}

#[tauri::command(async)]
pub fn send_repository_chat_message(
    input: SendRepositoryChatMessageInput,
    on_event: Channel<FreeChatEvent>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<RepositoryChatTurnDto>, CommandError> {
    let conversation_id = id(input.conversation_id)?;
    let repository_id =
        state.code_environment.conversation_repository(&conversation_id).map_err(error)?;
    let directory =
        state.code_environment.repository_working_directory(&repository_id).map_err(error)?;
    send_chat_event(&on_event, conversation_id.as_str(), FreeChatEventKind::Started, None);
    let result =
        state.free_chat.send_in_directory(&conversation_id, input.content, &directory, |event| {
            match event {
                RuntimeTurnEvent::ReasoningSummaryDelta(delta) => send_chat_event(
                    &on_event,
                    conversation_id.as_str(),
                    FreeChatEventKind::ReasoningDelta,
                    Some(delta),
                ),
                RuntimeTurnEvent::ResponseDelta(delta) => send_chat_event(
                    &on_event,
                    conversation_id.as_str(),
                    FreeChatEventKind::AnswerDelta,
                    Some(delta),
                ),
            }
        });
    match result {
        Ok(turn) => {
            let kind = match turn.status {
                FreeChatTurnStatus::Completed => FreeChatEventKind::Completed,
                FreeChatTurnStatus::Interrupted => FreeChatEventKind::Interrupted,
            };
            send_chat_event(&on_event, conversation_id.as_str(), kind, None);
            emit_chat_event(&app, conversation_id.as_str(), kind);
            Ok(CommandResponse::success(turn.into()))
        }
        Err(value) => {
            send_chat_event(&on_event, conversation_id.as_str(), FreeChatEventKind::Failed, None);
            Err(repository_chat_error(value))
        }
    }
}

#[tauri::command]
pub fn interrupt_repository_chat(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<RepositoryChatRuntimeDto>, CommandError> {
    let conversation_id = id(conversation_id)?;
    state.code_environment.conversation_repository(&conversation_id).map_err(error)?;
    state.free_chat.interrupt(&conversation_id).map_err(repository_chat_error)?;
    Ok(CommandResponse::success(RepositoryChatRuntimeDto { status: "interrupt_requested" }))
}

#[tauri::command]
pub fn open_worktree_conversation(
    input: OpenWorktreeConversationInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<RepositoryConversationDto>, CommandError> {
    let environment_id = id(input.environment_id)?;
    let environment =
        state.code_environment.worktree_context_by_id(&environment_id).map_err(error)?;
    let conversation = if let Some(conversation_id) =
        state.code_environment.worktree_conversation(&environment_id).map_err(error)?
    {
        state
            .conversations
            .open(&conversation_id)
            .map_err(conversation_error)?
            .ok_or_else(|| CommandError::not_found("O chat da worktree não existe mais."))?
    } else {
        let conversation = state
            .conversations
            .create_free(
                format!("{} · {}", environment.project_name, environment.branch),
                input.model_id,
            )
            .map_err(conversation_error)?;
        state
            .code_environment
            .bind_worktree_conversation(conversation.id(), &environment_id)
            .map_err(error)?;
        conversation
    };
    Ok(CommandResponse::success(RepositoryConversationDto::new(
        conversation,
        environment_id.as_str().to_owned(),
        "worktree",
    )))
}

#[tauri::command]
pub fn list_worktree_conversation_messages(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<RepositoryMessageDto>>, CommandError> {
    let conversation_id = id(conversation_id)?;
    state.code_environment.conversation_worktree(&conversation_id).map_err(error)?;
    state
        .conversations
        .messages(&conversation_id)
        .map(|items| items.into_iter().map(RepositoryMessageDto::from).collect())
        .map(CommandResponse::success)
        .map_err(conversation_error)
}

#[tauri::command(async)]
pub fn send_worktree_chat_message(
    input: SendWorktreeChatMessageInput,
    on_event: Channel<FreeChatEvent>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<RepositoryChatTurnDto>, CommandError> {
    let conversation_id = id(input.conversation_id)?;
    let environment_id =
        state.code_environment.conversation_worktree(&conversation_id).map_err(error)?;
    let directory =
        state.code_environment.worktree_working_directory(&environment_id).map_err(error)?;
    send_chat_event(&on_event, conversation_id.as_str(), FreeChatEventKind::Started, None);
    let result = state.free_chat.send_writable_in_directory(
        &conversation_id,
        input.content,
        &directory,
        |event| match event {
            RuntimeTurnEvent::ReasoningSummaryDelta(delta) => send_chat_event(
                &on_event,
                conversation_id.as_str(),
                FreeChatEventKind::ReasoningDelta,
                Some(delta),
            ),
            RuntimeTurnEvent::ResponseDelta(delta) => send_chat_event(
                &on_event,
                conversation_id.as_str(),
                FreeChatEventKind::AnswerDelta,
                Some(delta),
            ),
        },
    );
    match result {
        Ok(turn) => {
            let kind = match turn.status {
                FreeChatTurnStatus::Completed => FreeChatEventKind::Completed,
                FreeChatTurnStatus::Interrupted => FreeChatEventKind::Interrupted,
            };
            send_chat_event(&on_event, conversation_id.as_str(), kind, None);
            emit_chat_event(&app, conversation_id.as_str(), kind);
            Ok(CommandResponse::success(turn.into()))
        }
        Err(value) => {
            send_chat_event(&on_event, conversation_id.as_str(), FreeChatEventKind::Failed, None);
            Err(repository_chat_error(value))
        }
    }
}

#[tauri::command]
pub fn interrupt_worktree_chat(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<RepositoryChatRuntimeDto>, CommandError> {
    let conversation_id = id(conversation_id)?;
    state.code_environment.conversation_worktree(&conversation_id).map_err(error)?;
    state.free_chat.interrupt(&conversation_id).map_err(repository_chat_error)?;
    Ok(CommandResponse::success(RepositoryChatRuntimeDto { status: "interrupt_requested" }))
}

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
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmRepositoryImportInput {
    preview_id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkInput {
    title: String,
    objective: String,
    work_type: String,
    project_ids: Vec<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenWorkConversationInput {
    work_id: String,
    model_id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewProjectWorktreeInput {
    project_id: String,
    title: String,
    #[serde(default)]
    branch: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmProjectWorktreeInput {
    preview_id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenRepositoryConversationInput {
    repository_id: String,
    model_id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendRepositoryChatMessageInput {
    conversation_id: String,
    content: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenWorktreeConversationInput {
    environment_id: String,
    model_id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendWorktreeChatMessageInput {
    conversation_id: String,
    content: String,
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
pub struct WorkDto {
    id: String,
    title: String,
    objective: String,
    work_type: &'static str,
    status: &'static str,
    project_ids: Vec<String>,
    updated_at_epoch_millis: i64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeChangeDto {
    id: String,
    project_id: String,
    title: String,
    branch: String,
    state: &'static str,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeChangePreviewDto {
    id: String,
    project_id: String,
    project_name: String,
    title: String,
    branch: String,
    expires_at_epoch_millis: i64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryImportPreviewDto {
    id: String,
    name: String,
    branch: String,
    state: &'static str,
    already_imported: bool,
    expires_at_epoch_millis: i64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryConversationDto {
    id: String,
    scope: &'static str,
    target_id: String,
    title: String,
    model_id: String,
    created_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}
impl RepositoryConversationDto {
    fn new(value: Conversation, target_id: String, scope: &'static str) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            scope,
            target_id,
            title: value.title().to_owned(),
            model_id: value.model_id().to_owned(),
            created_at_epoch_millis: value.created_at_epoch_millis(),
            updated_at_epoch_millis: value.updated_at_epoch_millis(),
        }
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryMessageDto {
    id: String,
    conversation_id: String,
    author: &'static str,
    content: String,
    sequence: u64,
    created_at_epoch_millis: i64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryChatTurnDto {
    user_message: RepositoryMessageDto,
    assistant_message: Option<RepositoryMessageDto>,
    status: &'static str,
}
#[derive(Serialize)]
pub struct RepositoryChatRuntimeDto {
    status: &'static str,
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
impl From<WorkSummary> for WorkDto {
    fn from(value: WorkSummary) -> Self {
        Self {
            id: value.id,
            title: value.title,
            objective: value.objective,
            work_type: match value.work_type {
                WorkType::Feature => "feature",
                WorkType::Bug => "bug",
                WorkType::Refactor => "refactor",
                WorkType::Chore => "chore",
            },
            status: match value.status {
                WorkStatus::Active => "active",
                WorkStatus::Completed => "completed",
                WorkStatus::Archived => "archived",
            },
            project_ids: value.project_ids,
            updated_at_epoch_millis: value.updated_at_epoch_millis,
        }
    }
}
impl From<CodeChangeSummary> for CodeChangeDto {
    fn from(value: CodeChangeSummary) -> Self {
        Self {
            id: value.id,
            project_id: value.project_id,
            title: value.title,
            branch: value.branch,
            state: worktree_state(value.state),
        }
    }
}
impl From<CodeChangePreview> for CodeChangePreviewDto {
    fn from(value: CodeChangePreview) -> Self {
        Self {
            id: value.id,
            project_id: value.project_id,
            project_name: value.project_name,
            title: value.title,
            branch: value.branch,
            expires_at_epoch_millis: value.expires_at_epoch_millis,
        }
    }
}
impl From<RepositoryImportPreview> for RepositoryImportPreviewDto {
    fn from(value: RepositoryImportPreview) -> Self {
        Self {
            id: value.id,
            name: value.name,
            branch: value.branch,
            state: worktree_state(value.state),
            already_imported: value.already_imported,
            expires_at_epoch_millis: value.expires_at_epoch_millis,
        }
    }
}
impl From<Message> for RepositoryMessageDto {
    fn from(value: Message) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            conversation_id: value.conversation_id().as_str().to_owned(),
            author: match value.author() {
                MessageAuthor::User => "user",
                MessageAuthor::Assistant => "assistant",
            },
            content: value.content().to_owned(),
            sequence: value.sequence(),
            created_at_epoch_millis: value.created_at_epoch_millis(),
        }
    }
}
impl From<FreeChatTurn> for RepositoryChatTurnDto {
    fn from(value: FreeChatTurn) -> Self {
        Self {
            user_message: value.user_message.into(),
            assistant_message: value.assistant_message.map(Into::into),
            status: match value.status {
                FreeChatTurnStatus::Completed => "completed",
                FreeChatTurnStatus::Interrupted => "interrupted",
            },
        }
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
        | CodeEnvironmentUseCaseError::WorkMissing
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
fn conversation_error(value: ConversationUseCaseError<ConversationStoreError>) -> CommandError {
    match value {
        ConversationUseCaseError::Missing => {
            CommandError::not_found("O chat contextual não existe mais.")
        }
        ConversationUseCaseError::Domain(_) => {
            CommandError::validation("Os dados do chat contextual são inválidos.")
        }
        ConversationUseCaseError::ConfirmationRequired => {
            CommandError::conflict("A operação exige confirmação.")
        }
        ConversationUseCaseError::Repository(_) => {
            CommandError::unavailable("Não foi possível acessar o histórico do repositório.")
        }
    }
}
fn repository_chat_error(
    value: FreeChatUseCaseError<crate::infrastructure::CodexAppServerError>,
) -> CommandError {
    match value {
        FreeChatUseCaseError::Conversation(ConversationUseCaseError::Missing)
        | FreeChatUseCaseError::ConversationMissing
        | FreeChatUseCaseError::SessionMissing => {
            CommandError::not_found("O chat do repositório não está disponível.")
        }
        FreeChatUseCaseError::TurnInProgress => {
            CommandError::conflict("Este chat já possui uma resposta em andamento.")
        }
        FreeChatUseCaseError::NoActiveTurn => {
            CommandError::conflict("Não há resposta em andamento para interromper.")
        }
        FreeChatUseCaseError::Conversation(ConversationUseCaseError::Domain(_)) => {
            CommandError::validation("A mensagem do chat é inválida.")
        }
        FreeChatUseCaseError::Conversation(ConversationUseCaseError::ConfirmationRequired) => {
            CommandError::conflict("A operação exige confirmação.")
        }
        _ => CommandError::unavailable(
            "O Codex não concluiu a resposta no contexto deste repositório.",
        ),
    }
}
fn send_chat_event(
    channel: &Channel<FreeChatEvent>,
    conversation_id: &str,
    kind: FreeChatEventKind,
    delta: Option<String>,
) {
    let _ = channel.send(FreeChatEvent {
        conversation_id: conversation_id.to_owned(),
        kind,
        delta,
        occurred_at_epoch_millis: current_epoch_millis(),
    });
}
fn emit_chat_event(app: &AppHandle, conversation_id: &str, kind: FreeChatEventKind) {
    let _ = app.emit(
        FREE_CHAT_EVENT,
        FreeChatEvent {
            conversation_id: conversation_id.to_owned(),
            kind,
            delta: None,
            occurred_at_epoch_millis: current_epoch_millis(),
        },
    );
}
fn current_epoch_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |value| value.as_millis() as i64)
}
fn emit(app: &AppHandle, initiative_id: &str, action: &'static str) {
    let _ = app.emit(
        CODE_ENVIRONMENT_CHANGED_EVENT,
        CodeEnvironmentChangedEvent { initiative_id: initiative_id.to_owned(), action },
    );
}
