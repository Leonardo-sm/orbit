use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::{Conversation, ConversationDomainError, LocalId, Message, MessageAuthor};

pub trait ConversationRepository {
    type Error;
    fn save_conversation(&self, conversation: &Conversation) -> Result<(), Self::Error>;
    fn get_conversation(&self, id: &LocalId) -> Result<Option<Conversation>, Self::Error>;
    fn list_conversations(&self) -> Result<Vec<Conversation>, Self::Error>;
    fn append_message(&self, message: &Message) -> Result<(), Self::Error>;
    fn list_messages(&self, conversation_id: &LocalId) -> Result<Vec<Message>, Self::Error>;
    fn next_message_sequence(&self, conversation_id: &LocalId) -> Result<u64, Self::Error>;
    fn message_count(&self, conversation_id: &LocalId) -> Result<u64, Self::Error>;
    fn delete_conversation(&self, conversation_id: &LocalId) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteConversationPreview {
    pub conversation_id: LocalId,
    pub title: String,
    pub message_count: u64,
}

pub struct ConversationService<R> {
    repository: R,
}

impl<R: ConversationRepository> ConversationService<R> {
    #[must_use]
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn create_free(
        &self,
        title: impl Into<String>,
        model_id: impl Into<String>,
    ) -> Result<Conversation, ConversationUseCaseError<R::Error>> {
        let conversation =
            Conversation::create(LocalId::generate("conversation"), title, model_id, now())
                .map_err(ConversationUseCaseError::Domain)?;
        self.repository
            .save_conversation(&conversation)
            .map_err(ConversationUseCaseError::Repository)?;
        Ok(conversation)
    }
    pub fn select_model(
        &self,
        id: &LocalId,
        model_id: impl Into<String>,
    ) -> Result<Conversation, ConversationUseCaseError<R::Error>> {
        let conversation = self
            .repository
            .get_conversation(id)
            .map_err(ConversationUseCaseError::Repository)?
            .ok_or(ConversationUseCaseError::Missing)?;
        let updated =
            conversation.select_model(model_id, now()).map_err(ConversationUseCaseError::Domain)?;
        self.repository
            .save_conversation(&updated)
            .map_err(ConversationUseCaseError::Repository)?;
        Ok(updated)
    }
    pub fn preview_delete(
        &self,
        id: &LocalId,
    ) -> Result<DeleteConversationPreview, ConversationUseCaseError<R::Error>> {
        let conversation = self
            .repository
            .get_conversation(id)
            .map_err(ConversationUseCaseError::Repository)?
            .ok_or(ConversationUseCaseError::Missing)?;
        let message_count =
            self.repository.message_count(id).map_err(ConversationUseCaseError::Repository)?;
        Ok(DeleteConversationPreview {
            conversation_id: id.clone(),
            title: conversation.title().to_owned(),
            message_count,
        })
    }
    pub fn delete_confirmed(
        &self,
        id: &LocalId,
        confirmed: bool,
    ) -> Result<(), ConversationUseCaseError<R::Error>> {
        if !confirmed {
            return Err(ConversationUseCaseError::ConfirmationRequired);
        }
        if self
            .repository
            .get_conversation(id)
            .map_err(ConversationUseCaseError::Repository)?
            .is_none()
        {
            return Err(ConversationUseCaseError::Missing);
        }
        self.repository.delete_conversation(id).map_err(ConversationUseCaseError::Repository)
    }
    pub fn list(&self) -> Result<Vec<Conversation>, ConversationUseCaseError<R::Error>> {
        self.repository.list_conversations().map_err(ConversationUseCaseError::Repository)
    }
    pub fn open(
        &self,
        id: &LocalId,
    ) -> Result<Option<Conversation>, ConversationUseCaseError<R::Error>> {
        self.repository.get_conversation(id).map_err(ConversationUseCaseError::Repository)
    }
    pub fn rename(
        &self,
        id: &LocalId,
        title: impl Into<String>,
    ) -> Result<Conversation, ConversationUseCaseError<R::Error>> {
        let conversation = self
            .repository
            .get_conversation(id)
            .map_err(ConversationUseCaseError::Repository)?
            .ok_or(ConversationUseCaseError::Missing)?;
        let renamed =
            conversation.rename(title, now()).map_err(ConversationUseCaseError::Domain)?;
        self.repository
            .save_conversation(&renamed)
            .map_err(ConversationUseCaseError::Repository)?;
        Ok(renamed)
    }
    pub fn append_message(
        &self,
        conversation_id: &LocalId,
        author: MessageAuthor,
        content: impl Into<String>,
    ) -> Result<Message, ConversationUseCaseError<R::Error>> {
        if self
            .repository
            .get_conversation(conversation_id)
            .map_err(ConversationUseCaseError::Repository)?
            .is_none()
        {
            return Err(ConversationUseCaseError::Missing);
        }
        let message = Message::record(
            LocalId::generate("message"),
            conversation_id.clone(),
            author,
            content,
            self.repository
                .next_message_sequence(conversation_id)
                .map_err(ConversationUseCaseError::Repository)?,
            now(),
        )
        .map_err(ConversationUseCaseError::Domain)?;
        self.repository.append_message(&message).map_err(ConversationUseCaseError::Repository)?;
        Ok(message)
    }
    pub fn messages(
        &self,
        conversation_id: &LocalId,
    ) -> Result<Vec<Message>, ConversationUseCaseError<R::Error>> {
        if self
            .repository
            .get_conversation(conversation_id)
            .map_err(ConversationUseCaseError::Repository)?
            .is_none()
        {
            return Err(ConversationUseCaseError::Missing);
        }
        self.repository.list_messages(conversation_id).map_err(ConversationUseCaseError::Repository)
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |value| value.as_millis() as i64)
}

#[derive(Debug)]
pub enum ConversationUseCaseError<E> {
    ConfirmationRequired,
    Missing,
    Domain(ConversationDomainError),
    Repository(E),
}
