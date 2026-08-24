use serde::Serialize;

/// Stable, normalized event for a free conversation. It never contains runtime
/// IDs, process output, paths, approval payloads, or raw reasoning.
pub const FREE_CHAT_EVENT: &str = "orbit://free-chat-event";

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeChatEventKind {
    Started,
    Responding,
    ReasoningDelta,
    AnswerDelta,
    Completed,
    Interrupted,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeChatEvent {
    pub conversation_id: String,
    pub kind: FreeChatEventKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<String>,
    pub occurred_at_epoch_millis: i64,
}
