use super::{LocalId, WorkspaceDomainError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationScope {
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageAuthor {
    User,
    Assistant,
}

/// A local conversation. Runtime thread identifiers intentionally do not belong
/// to this entity or to its persisted representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversation {
    id: LocalId,
    scope: ConversationScope,
    title: String,
    model_id: String,
    created_at_epoch_millis: i64,
    updated_at_epoch_millis: i64,
}

impl Conversation {
    pub fn create(
        id: LocalId,
        title: impl Into<String>,
        model_id: impl Into<String>,
        now: i64,
    ) -> Result<Self, ConversationDomainError> {
        Ok(Self {
            id,
            scope: ConversationScope::Free,
            title: validate_title(title.into())?,
            model_id: validate_model_id(model_id.into())?,
            created_at_epoch_millis: now,
            updated_at_epoch_millis: now,
        })
    }

    #[must_use]
    pub const fn restore(
        id: LocalId,
        scope: ConversationScope,
        title: String,
        model_id: String,
        created_at_epoch_millis: i64,
        updated_at_epoch_millis: i64,
    ) -> Self {
        Self { id, scope, title, model_id, created_at_epoch_millis, updated_at_epoch_millis }
    }

    pub fn rename(
        &self,
        title: impl Into<String>,
        now: i64,
    ) -> Result<Self, ConversationDomainError> {
        Ok(Self {
            id: self.id.clone(),
            scope: self.scope,
            title: validate_title(title.into())?,
            model_id: self.model_id.clone(),
            created_at_epoch_millis: self.created_at_epoch_millis,
            updated_at_epoch_millis: now,
        })
    }
    pub fn select_model(
        &self,
        model_id: impl Into<String>,
        now: i64,
    ) -> Result<Self, ConversationDomainError> {
        Ok(Self {
            id: self.id.clone(),
            scope: self.scope,
            title: self.title.clone(),
            model_id: validate_model_id(model_id.into())?,
            created_at_epoch_millis: self.created_at_epoch_millis,
            updated_at_epoch_millis: now,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &LocalId {
        &self.id
    }
    #[must_use]
    pub const fn scope(&self) -> ConversationScope {
        self.scope
    }
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }
    #[must_use]
    pub fn model_id(&self) -> &str {
        &self.model_id
    }
    #[must_use]
    pub const fn created_at_epoch_millis(&self) -> i64 {
        self.created_at_epoch_millis
    }
    #[must_use]
    pub const fn updated_at_epoch_millis(&self) -> i64 {
        self.updated_at_epoch_millis
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    id: LocalId,
    conversation_id: LocalId,
    author: MessageAuthor,
    content: String,
    sequence: u64,
    created_at_epoch_millis: i64,
}

impl Message {
    pub fn record(
        id: LocalId,
        conversation_id: LocalId,
        author: MessageAuthor,
        content: impl Into<String>,
        sequence: u64,
        now: i64,
    ) -> Result<Self, ConversationDomainError> {
        if sequence == 0 {
            return Err(ConversationDomainError::InvalidSequence);
        }
        Ok(Self {
            id,
            conversation_id,
            author,
            content: validate_content(content.into())?,
            sequence,
            created_at_epoch_millis: now,
        })
    }

    #[must_use]
    pub const fn restore(
        id: LocalId,
        conversation_id: LocalId,
        author: MessageAuthor,
        content: String,
        sequence: u64,
        created_at_epoch_millis: i64,
    ) -> Self {
        Self { id, conversation_id, author, content, sequence, created_at_epoch_millis }
    }

    #[must_use]
    pub const fn id(&self) -> &LocalId {
        &self.id
    }
    #[must_use]
    pub const fn conversation_id(&self) -> &LocalId {
        &self.conversation_id
    }
    #[must_use]
    pub const fn author(&self) -> MessageAuthor {
        self.author
    }
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }
    #[must_use]
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }
    #[must_use]
    pub const fn created_at_epoch_millis(&self) -> i64 {
        self.created_at_epoch_millis
    }
}

fn validate_title(value: String) -> Result<String, ConversationDomainError> {
    let value = value.trim();
    if value.is_empty() || value.len() > 160 {
        return Err(ConversationDomainError::InvalidTitle);
    }
    Ok(value.to_owned())
}

fn validate_content(value: String) -> Result<String, ConversationDomainError> {
    let value = value.trim();
    if value.is_empty() || value.len() > 16_000 {
        return Err(ConversationDomainError::InvalidContent);
    }
    Ok(value.to_owned())
}

fn validate_model_id(value: String) -> Result<String, ConversationDomainError> {
    match value.trim() {
        "gpt-5.6-sol" | "gpt-5.6-terra" | "gpt-5.6-luna" | "gpt-5.5" | "gpt-5.2" => {
            Ok(value.trim().to_owned())
        }
        _ => Err(ConversationDomainError::InvalidModel),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConversationDomainError {
    InvalidTitle,
    InvalidContent,
    InvalidSequence,
    InvalidIdentifier,
    InvalidModel,
}

impl From<WorkspaceDomainError> for ConversationDomainError {
    fn from(_: WorkspaceDomainError) -> Self {
        Self::InvalidIdentifier
    }
}
