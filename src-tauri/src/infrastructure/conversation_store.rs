use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};

use rusqlite::{params, Connection};

use crate::{
    application::ConversationRepository,
    domain::{Conversation, ConversationScope, LocalId, Message, MessageAuthor},
};

/// SQLite storage for user-authored chat history. It deliberately stores no
/// provider thread IDs, tokens, stderr, command lines, or transport logs.
pub struct SqliteConversationStore {
    connection: Mutex<Connection>,
}

impl SqliteConversationStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ConversationStoreError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(path)?;
        migrate(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, ConversationStoreError> {
        let connection = Connection::open_in_memory()?;
        migrate(&connection)?;
        Ok(Self { connection: Mutex::new(connection) })
    }
    fn connection(&self) -> Result<MutexGuard<'_, Connection>, ConversationStoreError> {
        self.connection.lock().map_err(|_| ConversationStoreError::LockUnavailable)
    }
}

impl ConversationRepository for SqliteConversationStore {
    type Error = ConversationStoreError;
    fn save_conversation(&self, value: &Conversation) -> Result<(), Self::Error> {
        self.connection()?.execute("INSERT INTO conversations (id, scope, title, created_at_epoch_millis, updated_at_epoch_millis) VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(id) DO UPDATE SET title = excluded.title, updated_at_epoch_millis = excluded.updated_at_epoch_millis", params![value.id().as_str(), scope(value.scope()), value.title(), value.created_at_epoch_millis(), value.updated_at_epoch_millis()])?;
        Ok(())
    }
    fn get_conversation(&self, id: &LocalId) -> Result<Option<Conversation>, Self::Error> {
        let binding = self.connection()?;
        let mut statement = binding.prepare("SELECT id, scope, title, created_at_epoch_millis, updated_at_epoch_millis FROM conversations WHERE id = ?1")?;
        let mut rows = statement.query(params![id.as_str()])?;
        Ok(rows.next()?.map(conversation_row).transpose()?)
    }
    fn list_conversations(&self) -> Result<Vec<Conversation>, Self::Error> {
        let binding = self.connection()?;
        let mut statement = binding.prepare("SELECT id, scope, title, created_at_epoch_millis, updated_at_epoch_millis FROM conversations ORDER BY updated_at_epoch_millis DESC, id DESC")?;
        let conversations =
            statement.query_map([], conversation_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(conversations)
    }
    fn append_message(&self, value: &Message) -> Result<(), Self::Error> {
        self.connection()?.execute("INSERT INTO conversation_messages (id, conversation_id, author, content, sequence, created_at_epoch_millis) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![value.id().as_str(), value.conversation_id().as_str(), author(value.author()), value.content(), value.sequence() as i64, value.created_at_epoch_millis()])?;
        Ok(())
    }
    fn list_messages(&self, conversation_id: &LocalId) -> Result<Vec<Message>, Self::Error> {
        let binding = self.connection()?;
        let mut statement = binding.prepare("SELECT id, conversation_id, author, content, sequence, created_at_epoch_millis FROM conversation_messages WHERE conversation_id = ?1 ORDER BY sequence ASC")?;
        let messages = statement
            .query_map(params![conversation_id.as_str()], message_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(messages)
    }
    fn next_message_sequence(&self, conversation_id: &LocalId) -> Result<u64, Self::Error> {
        let value: i64 = self.connection()?.query_row("SELECT COALESCE(MAX(sequence), 0) + 1 FROM conversation_messages WHERE conversation_id = ?1", params![conversation_id.as_str()], |row| row.get(0))?;
        u64::try_from(value).map_err(|_| ConversationStoreError::InvalidData)
    }
}

fn migrate(connection: &Connection) -> Result<(), ConversationStoreError> {
    connection.execute_batch("PRAGMA foreign_keys = ON; CREATE TABLE IF NOT EXISTS conversations (id TEXT PRIMARY KEY NOT NULL, scope TEXT NOT NULL CHECK(scope = 'free'), title TEXT NOT NULL, created_at_epoch_millis INTEGER NOT NULL, updated_at_epoch_millis INTEGER NOT NULL); CREATE INDEX IF NOT EXISTS conversations_updated_idx ON conversations(updated_at_epoch_millis DESC); CREATE TABLE IF NOT EXISTS conversation_messages (id TEXT PRIMARY KEY NOT NULL, conversation_id TEXT NOT NULL REFERENCES conversations(id), author TEXT NOT NULL CHECK(author IN ('user', 'assistant')), content TEXT NOT NULL, sequence INTEGER NOT NULL CHECK(sequence > 0), created_at_epoch_millis INTEGER NOT NULL, UNIQUE(conversation_id, sequence)); CREATE INDEX IF NOT EXISTS conversation_messages_order_idx ON conversation_messages(conversation_id, sequence);")?;
    Ok(())
}
fn conversation_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Conversation> {
    Ok(Conversation::restore(
        id(row.get(0)?)?,
        conversation_scope(&row.get::<_, String>(1)?)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}
fn message_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Message> {
    let sequence: i64 = row.get(4)?;
    Ok(Message::restore(
        id(row.get(0)?)?,
        id(row.get(1)?)?,
        message_author(&row.get::<_, String>(2)?)?,
        row.get(3)?,
        u64::try_from(sequence).map_err(|_| rusqlite::Error::InvalidQuery)?,
        row.get(5)?,
    ))
}
fn id(value: String) -> rusqlite::Result<LocalId> {
    LocalId::new(value).map_err(|_| rusqlite::Error::InvalidQuery)
}
const fn scope(value: ConversationScope) -> &'static str {
    match value {
        ConversationScope::Free => "free",
    }
}
fn conversation_scope(value: &str) -> rusqlite::Result<ConversationScope> {
    match value {
        "free" => Ok(ConversationScope::Free),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}
const fn author(value: MessageAuthor) -> &'static str {
    match value {
        MessageAuthor::User => "user",
        MessageAuthor::Assistant => "assistant",
    }
}
fn message_author(value: &str) -> rusqlite::Result<MessageAuthor> {
    match value {
        "user" => Ok(MessageAuthor::User),
        "assistant" => Ok(MessageAuthor::Assistant),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

#[derive(Debug)]
pub enum ConversationStoreError {
    Sql(rusqlite::Error),
    Io(std::io::Error),
    LockUnavailable,
    InvalidData,
}
impl From<rusqlite::Error> for ConversationStoreError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sql(value)
    }
}
impl From<std::io::Error> for ConversationStoreError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[cfg(test)]
mod tests {
    use super::SqliteConversationStore;
    use crate::{application::ConversationService, domain::MessageAuthor};
    #[test]
    fn persists_messages_in_sequence() {
        let service = ConversationService::new(SqliteConversationStore::open_in_memory().unwrap());
        let conversation = service.create_free("Exploração").unwrap();
        service.append_message(conversation.id(), MessageAuthor::User, "Primeira").unwrap();
        service.append_message(conversation.id(), MessageAuthor::Assistant, "Resposta").unwrap();
        let messages = service.messages(conversation.id()).unwrap();
        assert_eq!(messages.iter().map(|value| value.sequence()).collect::<Vec<_>>(), vec![1, 2]);
    }
    #[test]
    fn reopens_history_from_the_same_database() {
        let path =
            std::env::temp_dir().join(format!("orbit-conversation-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let first = ConversationService::new(SqliteConversationStore::open(&path).unwrap());
        let conversation = first.create_free("Persistida").unwrap();
        first.append_message(conversation.id(), MessageAuthor::User, "Olá").unwrap();
        drop(first);
        let reopened = ConversationService::new(SqliteConversationStore::open(&path).unwrap());
        assert_eq!(reopened.open(conversation.id()).unwrap().unwrap().title(), "Persistida");
        assert_eq!(reopened.messages(conversation.id()).unwrap().len(), 1);
        let _ = std::fs::remove_file(path);
    }
}
