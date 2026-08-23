use std::{collections::HashMap, path::PathBuf, sync::Mutex};

use crate::{
    application::{
        ConversationService, ConversationUseCaseError, InteractiveAgentSession,
        RuntimeThreadReference, RuntimeTurnState,
    },
    domain::{LocalId, Message, MessageAuthor},
    infrastructure::{
        CodexAppServerClient, CodexAppServerError, CodexAppServerGateway, CodexAppServerProcess,
        ConversationStoreError, SqliteConversationStore,
    },
};

pub trait FreeChatSessionFactory {
    type Session: InteractiveAgentSession;
    fn start(&self) -> Result<Self::Session, <Self::Session as InteractiveAgentSession>::Error>;
}

impl FreeChatSessionFactory for CodexAppServerGateway {
    type Session = CodexAppServerClient<CodexAppServerProcess>;
    fn start(&self) -> Result<Self::Session, CodexAppServerError> {
        CodexAppServerGateway::start(self)
    }
}

struct LiveFreeChatSession<S> {
    session: S,
    thread: RuntimeThreadReference,
    active_turn: Option<crate::application::RuntimeTurnReference>,
}

/// Native owner for free chats. Provider thread/turn IDs live only in memory;
/// the SQLite history contains solely the user-visible conversation content.
pub struct FreeChatService<F: FreeChatSessionFactory> {
    conversations: ConversationService<SqliteConversationStore>,
    factory: F,
    runtime_directory: PathBuf,
    sessions: Mutex<HashMap<String, LiveFreeChatSession<F::Session>>>,
}

impl<F: FreeChatSessionFactory> FreeChatService<F> {
    #[must_use]
    pub fn new(
        conversations: ConversationService<SqliteConversationStore>,
        factory: F,
        runtime_directory: PathBuf,
    ) -> Self {
        Self { conversations, factory, runtime_directory, sessions: Mutex::new(HashMap::new()) }
    }

    pub fn start(
        &self,
        conversation_id: &LocalId,
    ) -> Result<
        (),
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        if self
            .conversations
            .open(conversation_id)
            .map_err(FreeChatUseCaseError::Conversation)?
            .is_none()
        {
            return Err(FreeChatUseCaseError::ConversationMissing);
        }
        let mut sessions = self.sessions.lock().map_err(|_| FreeChatUseCaseError::Unavailable)?;
        if sessions.contains_key(conversation_id.as_str()) {
            return Ok(());
        }
        std::fs::create_dir_all(&self.runtime_directory)
            .map_err(|_| FreeChatUseCaseError::Unavailable)?;
        let mut session = self.factory.start().map_err(FreeChatUseCaseError::Runtime)?;
        session.initialize().map_err(FreeChatUseCaseError::Runtime)?;
        let thread =
            session.start_thread(&self.runtime_directory).map_err(FreeChatUseCaseError::Runtime)?;
        sessions.insert(
            conversation_id.as_str().to_owned(),
            LiveFreeChatSession { session, thread, active_turn: None },
        );
        Ok(())
    }

    pub fn send(
        &self,
        conversation_id: &LocalId,
        prompt: impl Into<String>,
    ) -> Result<
        FreeChatTurn,
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        let user_message = self
            .conversations
            .append_message(conversation_id, MessageAuthor::User, prompt)
            .map_err(FreeChatUseCaseError::Conversation)?;
        self.start(conversation_id)?;
        let mut sessions = self.sessions.lock().map_err(|_| FreeChatUseCaseError::Unavailable)?;
        let live =
            sessions.get_mut(conversation_id.as_str()).ok_or(FreeChatUseCaseError::Unavailable)?;
        if live.active_turn.is_some() {
            return Err(FreeChatUseCaseError::TurnInProgress);
        }
        let turn = live
            .session
            .start_turn(&live.thread, user_message.content())
            .map_err(FreeChatUseCaseError::Runtime)?;
        live.active_turn = Some(turn.clone());
        let completion = live
            .session
            .wait_for_turn(&live.thread, &turn)
            .map_err(FreeChatUseCaseError::Runtime)?;
        live.active_turn = None;
        match completion.state {
            RuntimeTurnState::Completed => {
                let response =
                    completion.response.ok_or(FreeChatUseCaseError::FinalResponseMissing)?;
                let assistant_message = self
                    .conversations
                    .append_message(conversation_id, MessageAuthor::Assistant, response)
                    .map_err(FreeChatUseCaseError::Conversation)?;
                Ok(FreeChatTurn {
                    user_message,
                    assistant_message: Some(assistant_message),
                    status: FreeChatTurnStatus::Completed,
                })
            }
            RuntimeTurnState::Interrupted => Ok(FreeChatTurn {
                user_message,
                assistant_message: None,
                status: FreeChatTurnStatus::Interrupted,
            }),
            RuntimeTurnState::Failed => Err(FreeChatUseCaseError::RuntimeFailed),
        }
    }

    pub fn interrupt(
        &self,
        conversation_id: &LocalId,
    ) -> Result<
        (),
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        let mut sessions = self.sessions.lock().map_err(|_| FreeChatUseCaseError::Unavailable)?;
        let live = sessions
            .get_mut(conversation_id.as_str())
            .ok_or(FreeChatUseCaseError::SessionMissing)?;
        let turn = live.active_turn.clone().ok_or(FreeChatUseCaseError::NoActiveTurn)?;
        live.session.interrupt_turn(&live.thread, &turn).map_err(FreeChatUseCaseError::Runtime)
    }

    pub fn close(
        &self,
        conversation_id: &LocalId,
    ) -> Result<
        (),
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        let session = self
            .sessions
            .lock()
            .map_err(|_| FreeChatUseCaseError::Unavailable)?
            .remove(conversation_id.as_str());
        if let Some(mut session) = session {
            session.session.close().map_err(FreeChatUseCaseError::Runtime)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreeChatTurnStatus {
    Completed,
    Interrupted,
}
#[derive(Debug, Clone)]
pub struct FreeChatTurn {
    pub user_message: Message,
    pub assistant_message: Option<Message>,
    pub status: FreeChatTurnStatus,
}
#[derive(Debug)]
pub enum FreeChatUseCaseError<E> {
    Conversation(ConversationUseCaseError<ConversationStoreError>),
    ConversationMissing,
    FinalResponseMissing,
    NoActiveTurn,
    Runtime(E),
    RuntimeFailed,
    SessionMissing,
    TurnInProgress,
    Unavailable,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{RuntimeTurnCompletion, RuntimeTurnReference};
    use std::{cell::RefCell, path::Path, rc::Rc};

    #[derive(Debug)]
    struct FakeError;
    impl std::fmt::Display for FakeError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("fake")
        }
    }
    impl std::error::Error for FakeError {}
    struct FakeSession {
        completion: RuntimeTurnCompletion,
        prompts: Rc<RefCell<Vec<String>>>,
    }
    impl InteractiveAgentSession for FakeSession {
        type Error = FakeError;
        fn initialize(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
        fn start_thread(&mut self, _: &Path) -> Result<RuntimeThreadReference, Self::Error> {
            Ok(RuntimeThreadReference::new("thread".into()))
        }
        fn start_turn(
            &mut self,
            _: &RuntimeThreadReference,
            prompt: &str,
        ) -> Result<RuntimeTurnReference, Self::Error> {
            self.prompts.borrow_mut().push(prompt.into());
            Ok(RuntimeTurnReference::new("turn".into()))
        }
        fn interrupt_turn(
            &mut self,
            _: &RuntimeThreadReference,
            _: &RuntimeTurnReference,
        ) -> Result<(), Self::Error> {
            Ok(())
        }
        fn wait_for_turn(
            &mut self,
            _: &RuntimeThreadReference,
            _: &RuntimeTurnReference,
        ) -> Result<RuntimeTurnCompletion, Self::Error> {
            Ok(self.completion.clone())
        }
        fn close(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
    }
    struct FakeFactory {
        completion: RuntimeTurnCompletion,
        prompts: Rc<RefCell<Vec<String>>>,
    }
    impl FreeChatSessionFactory for FakeFactory {
        type Session = FakeSession;
        fn start(&self) -> Result<Self::Session, FakeError> {
            Ok(FakeSession { completion: self.completion.clone(), prompts: self.prompts.clone() })
        }
    }
    #[test]
    fn persists_user_message_before_a_valid_final_response() {
        let conversations =
            ConversationService::new(SqliteConversationStore::open_in_memory().unwrap());
        let conversation = conversations.create_free("Teste").unwrap();
        let prompts = Rc::new(RefCell::new(Vec::new()));
        let service = FreeChatService::new(
            conversations,
            FakeFactory {
                completion: RuntimeTurnCompletion {
                    state: RuntimeTurnState::Completed,
                    response: Some("Resposta".into()),
                },
                prompts: prompts.clone(),
            },
            std::env::temp_dir().join("orbit-free-chat-test"),
        );
        let result = service.send(conversation.id(), "Pergunta").unwrap();
        assert_eq!(result.status, FreeChatTurnStatus::Completed);
        assert_eq!(result.assistant_message.unwrap().content(), "Resposta");
        assert_eq!(prompts.borrow().as_slice(), ["Pergunta"]);
    }
    #[test]
    fn keeps_user_message_when_runtime_fails_before_a_final_response() {
        let conversations =
            ConversationService::new(SqliteConversationStore::open_in_memory().unwrap());
        let conversation = conversations.create_free("Teste").unwrap();
        let service = FreeChatService::new(
            conversations,
            FakeFactory {
                completion: RuntimeTurnCompletion {
                    state: RuntimeTurnState::Failed,
                    response: None,
                },
                prompts: Rc::new(RefCell::new(Vec::new())),
            },
            std::env::temp_dir().join("orbit-free-chat-test"),
        );
        assert!(matches!(
            service.send(conversation.id(), "Pergunta"),
            Err(FreeChatUseCaseError::RuntimeFailed)
        ));
        assert_eq!(service.conversations.messages(conversation.id()).unwrap().len(), 1);
    }
}
