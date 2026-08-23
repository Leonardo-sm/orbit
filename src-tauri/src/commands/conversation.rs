use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::{
    application::{
        AppState, ConversationUseCaseError, FreeChatTurn, FreeChatTurnStatus, FreeChatUseCaseError,
    },
    commands::contract::{CommandError, CommandResponse},
    domain::{Conversation, ConversationScope, LocalId, Message, MessageAuthor},
    events::{FreeChatEvent, FreeChatEventKind, FREE_CHAT_EVENT},
    infrastructure::ConversationStoreError,
};

#[tauri::command]
pub fn create_free_conversation(
    input: CreateConversationInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<ConversationDto>, CommandError> {
    state
        .conversations
        .create_free(input.title)
        .map(ConversationDto::from)
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn list_free_conversations(
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<ConversationDto>>, CommandError> {
    state
        .conversations
        .list()
        .map(|items| items.into_iter().map(ConversationDto::from).collect())
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn get_free_conversation(
    id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Option<ConversationDto>>, CommandError> {
    state
        .conversations
        .open(&parse_id(id)?)
        .map(|value| value.map(ConversationDto::from))
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn rename_free_conversation(
    input: RenameConversationInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<ConversationDto>, CommandError> {
    state
        .conversations
        .rename(&parse_id(input.id)?, input.title)
        .map(ConversationDto::from)
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn append_free_conversation_message(
    input: AppendMessageInput,
    state: State<'_, AppState>,
) -> Result<CommandResponse<MessageDto>, CommandError> {
    state
        .conversations
        .append_message(&parse_id(input.conversation_id)?, author(&input.author)?, input.content)
        .map(MessageDto::from)
        .map(CommandResponse::success)
        .map_err(error)
}
#[tauri::command]
pub fn list_free_conversation_messages(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<CommandResponse<Vec<MessageDto>>, CommandError> {
    state
        .conversations
        .messages(&parse_id(conversation_id)?)
        .map(|items| items.into_iter().map(MessageDto::from).collect())
        .map(CommandResponse::success)
        .map_err(error)
}

/// Opens a native-owned runtime for one free conversation. No filesystem path,
/// shell argument, runtime ID, or provider payload crosses this boundary.
#[tauri::command]
pub fn start_free_chat(
    conversation_id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<FreeChatRuntimeDto>, CommandError> {
    let id = parse_id(conversation_id)?;
    state
        .free_chat
        .start(&id)
        .map(|()| {
            emit_free_chat_event(&app, id.as_str(), FreeChatEventKind::Started);
            FreeChatRuntimeDto { status: "ready" }
        })
        .map(CommandResponse::success)
        .map_err(free_chat_error)
}

#[tauri::command]
pub fn send_free_chat_message(
    input: SendFreeChatMessageInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<FreeChatTurnDto>, CommandError> {
    let id = parse_id(input.conversation_id)?;
    emit_free_chat_event(&app, id.as_str(), FreeChatEventKind::Responding);
    state
        .free_chat
        .send(&id, input.content)
        .map(|turn| {
            emit_free_chat_event(
                &app,
                id.as_str(),
                match turn.status {
                    FreeChatTurnStatus::Completed => FreeChatEventKind::Completed,
                    FreeChatTurnStatus::Interrupted => FreeChatEventKind::Interrupted,
                },
            );
            FreeChatTurnDto::from(turn)
        })
        .map(CommandResponse::success)
        .map_err(free_chat_error)
}

#[tauri::command]
pub fn interrupt_free_chat(
    conversation_id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<CommandResponse<FreeChatRuntimeDto>, CommandError> {
    let id = parse_id(conversation_id)?;
    state
        .free_chat
        .interrupt(&id)
        .map(|()| {
            emit_free_chat_event(&app, id.as_str(), FreeChatEventKind::Interrupted);
            FreeChatRuntimeDto { status: "interrupt_requested" }
        })
        .map(CommandResponse::success)
        .map_err(free_chat_error)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateConversationInput {
    title: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameConversationInput {
    id: String,
    title: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppendMessageInput {
    conversation_id: String,
    author: String,
    content: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendFreeChatMessageInput {
    conversation_id: String,
    content: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationDto {
    id: String,
    scope: &'static str,
    title: String,
    created_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageDto {
    id: String,
    conversation_id: String,
    author: &'static str,
    content: String,
    sequence: u64,
    created_at_epoch_millis: i64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeChatRuntimeDto {
    status: &'static str,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeChatTurnDto {
    user_message: MessageDto,
    assistant_message: Option<MessageDto>,
    status: &'static str,
}
impl From<Conversation> for ConversationDto {
    fn from(value: Conversation) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            scope: scope(value.scope()),
            title: value.title().to_owned(),
            created_at_epoch_millis: value.created_at_epoch_millis(),
            updated_at_epoch_millis: value.updated_at_epoch_millis(),
        }
    }
}
impl From<Message> for MessageDto {
    fn from(value: Message) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            conversation_id: value.conversation_id().as_str().to_owned(),
            author: message_author(value.author()),
            content: value.content().to_owned(),
            sequence: value.sequence(),
            created_at_epoch_millis: value.created_at_epoch_millis(),
        }
    }
}
impl From<FreeChatTurn> for FreeChatTurnDto {
    fn from(value: FreeChatTurn) -> Self {
        Self {
            user_message: MessageDto::from(value.user_message),
            assistant_message: value.assistant_message.map(MessageDto::from),
            status: match value.status {
                FreeChatTurnStatus::Completed => "completed",
                FreeChatTurnStatus::Interrupted => "interrupted",
            },
        }
    }
}
fn parse_id(value: String) -> Result<LocalId, CommandError> {
    LocalId::new(value).map_err(|_| CommandError::validation("Identificador de conversa inválido."))
}
fn author(value: &str) -> Result<MessageAuthor, CommandError> {
    match value {
        "user" => Ok(MessageAuthor::User),
        "assistant" => Ok(MessageAuthor::Assistant),
        _ => Err(CommandError::validation("Autoria de mensagem inválida.")),
    }
}
const fn scope(value: ConversationScope) -> &'static str {
    match value {
        ConversationScope::Free => "free",
    }
}
const fn message_author(value: MessageAuthor) -> &'static str {
    match value {
        MessageAuthor::User => "user",
        MessageAuthor::Assistant => "assistant",
    }
}
fn error(value: ConversationUseCaseError<ConversationStoreError>) -> CommandError {
    match value {
        ConversationUseCaseError::Missing => CommandError::not_found("A conversa não existe mais."),
        ConversationUseCaseError::Domain(_) => {
            CommandError::validation("Os dados da conversa são inválidos.")
        }
        ConversationUseCaseError::Repository(_) => {
            CommandError::unavailable("Não foi possível acessar o histórico local agora.")
        }
    }
}
fn free_chat_error(
    value: FreeChatUseCaseError<crate::infrastructure::CodexAppServerError>,
) -> CommandError {
    match value {
        FreeChatUseCaseError::Conversation(ConversationUseCaseError::Missing)
        | FreeChatUseCaseError::ConversationMissing
        | FreeChatUseCaseError::SessionMissing => {
            CommandError::not_found("A conversa livre não está disponível.")
        }
        FreeChatUseCaseError::Conversation(ConversationUseCaseError::Domain(_)) => {
            CommandError::validation("A mensagem do chat é inválida.")
        }
        FreeChatUseCaseError::TurnInProgress => {
            CommandError::conflict("Esta conversa já possui uma resposta em andamento.")
        }
        FreeChatUseCaseError::NoActiveTurn => {
            CommandError::conflict("Não há resposta em andamento para interromper.")
        }
        FreeChatUseCaseError::FinalResponseMissing | FreeChatUseCaseError::RuntimeFailed => {
            CommandError::unavailable("O Codex não concluiu uma resposta válida. Tente novamente.")
        }
        FreeChatUseCaseError::Conversation(ConversationUseCaseError::Repository(_))
        | FreeChatUseCaseError::Runtime(_)
        | FreeChatUseCaseError::Unavailable => CommandError::unavailable(
            "O runtime Codex não está disponível agora. O histórico local foi preservado.",
        ),
    }
}
fn emit_free_chat_event(app: &AppHandle, conversation_id: &str, kind: FreeChatEventKind) {
    let _ = app.emit(
        FREE_CHAT_EVENT,
        FreeChatEvent {
            conversation_id: conversation_id.to_owned(),
            kind,
            occurred_at_epoch_millis: current_epoch_millis(),
        },
    );
}
fn current_epoch_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |value| value.as_millis() as i64)
}
