use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use crate::{
    application::{
        ConversationService, ConversationUseCaseError, InteractiveAgentSession, RuntimeAccess,
        RuntimeThreadReference, RuntimeTurnEvent, RuntimeTurnState,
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
    session: Arc<S>,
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
        std::fs::create_dir_all(&self.runtime_directory)
            .map_err(|_| FreeChatUseCaseError::Unavailable)?;
        self.start_in_directory(conversation_id, &self.runtime_directory)
    }

    pub fn start_in_directory(
        &self,
        conversation_id: &LocalId,
        working_directory: &Path,
    ) -> Result<
        (),
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        self.start_in_directory_with_access(
            conversation_id,
            working_directory,
            RuntimeAccess::ReadOnly,
        )
    }

    pub fn start_writable_in_directory(
        &self,
        conversation_id: &LocalId,
        working_directory: &Path,
    ) -> Result<
        (),
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        self.start_in_directory_with_access(
            conversation_id,
            working_directory,
            RuntimeAccess::WorkspaceWrite,
        )
    }

    fn start_in_directory_with_access(
        &self,
        conversation_id: &LocalId,
        working_directory: &Path,
        access: RuntimeAccess,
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
        if !working_directory.is_dir() {
            return Err(FreeChatUseCaseError::Unavailable);
        }
        let session = self.factory.start().map_err(FreeChatUseCaseError::Runtime)?;
        session.initialize().map_err(FreeChatUseCaseError::Runtime)?;
        let thread = session
            .start_thread_with_access(working_directory, access)
            .map_err(FreeChatUseCaseError::Runtime)?;
        sessions.insert(
            conversation_id.as_str().to_owned(),
            LiveFreeChatSession { session: Arc::new(session), thread, active_turn: None },
        );
        Ok(())
    }

    pub fn send(
        &self,
        conversation_id: &LocalId,
        prompt: impl Into<String>,
        on_event: impl FnMut(RuntimeTurnEvent),
    ) -> Result<
        FreeChatTurn,
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        let runtime_directory = self.runtime_directory.clone();
        self.send_in_directory(conversation_id, prompt, &runtime_directory, on_event)
    }

    pub fn send_writable_in_directory(
        &self,
        conversation_id: &LocalId,
        prompt: impl Into<String>,
        working_directory: &Path,
        on_event: impl FnMut(RuntimeTurnEvent),
    ) -> Result<
        FreeChatTurn,
        FreeChatUseCaseError<
            <<F as FreeChatSessionFactory>::Session as InteractiveAgentSession>::Error,
        >,
    > {
        self.start_writable_in_directory(conversation_id, working_directory)?;
        self.send_in_directory(conversation_id, prompt, working_directory, on_event)
    }

    pub fn send_in_directory(
        &self,
        conversation_id: &LocalId,
        prompt: impl Into<String>,
        working_directory: &Path,
        mut on_event: impl FnMut(RuntimeTurnEvent),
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
        let model_id = self
            .conversations
            .open(conversation_id)
            .map_err(FreeChatUseCaseError::Conversation)?
            .ok_or(FreeChatUseCaseError::ConversationMissing)?
            .model_id()
            .to_owned();
        self.start_in_directory(conversation_id, working_directory)?;
        let (session, thread, turn) = {
            let mut sessions =
                self.sessions.lock().map_err(|_| FreeChatUseCaseError::Unavailable)?;
            let live = sessions
                .get_mut(conversation_id.as_str())
                .ok_or(FreeChatUseCaseError::Unavailable)?;
            if live.active_turn.is_some() {
                return Err(FreeChatUseCaseError::TurnInProgress);
            }
            let turn = live
                .session
                .start_turn(&live.thread, user_message.content(), &model_id)
                .map_err(FreeChatUseCaseError::Runtime)?;
            live.active_turn = Some(turn.clone());
            (Arc::clone(&live.session), live.thread.clone(), turn)
        };
        let completion = session
            .wait_for_turn(&thread, &turn, &mut on_event)
            .map_err(FreeChatUseCaseError::Runtime);
        if let Ok(mut sessions) = self.sessions.lock() {
            if let Some(live) = sessions.get_mut(conversation_id.as_str()) {
                live.active_turn = None;
            }
        }
        let completion = completion?;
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
        let (session, thread, turn) = {
            let sessions = self.sessions.lock().map_err(|_| FreeChatUseCaseError::Unavailable)?;
            let live = sessions
                .get(conversation_id.as_str())
                .ok_or(FreeChatUseCaseError::SessionMissing)?;
            let turn = live.active_turn.clone().ok_or(FreeChatUseCaseError::NoActiveTurn)?;
            (Arc::clone(&live.session), live.thread.clone(), turn)
        };
        session.interrupt_turn(&thread, &turn).map_err(FreeChatUseCaseError::Runtime)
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
        if let Some(session) = session {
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
        fn initialize(&self) -> Result<(), Self::Error> {
            Ok(())
        }
        fn start_thread(&self, _: &Path) -> Result<RuntimeThreadReference, Self::Error> {
            Ok(RuntimeThreadReference::new("thread".into()))
        }
        fn start_turn(
            &self,
            _: &RuntimeThreadReference,
            prompt: &str,
            model_id: &str,
        ) -> Result<RuntimeTurnReference, Self::Error> {
            self.prompts.borrow_mut().push(format!("{model_id}:{prompt}"));
            Ok(RuntimeTurnReference::new("turn".into()))
        }
        fn interrupt_turn(
            &self,
            _: &RuntimeThreadReference,
            _: &RuntimeTurnReference,
        ) -> Result<(), Self::Error> {
            Ok(())
        }
        fn wait_for_turn(
            &self,
            _: &RuntimeThreadReference,
            _: &RuntimeTurnReference,
            _: &mut dyn FnMut(RuntimeTurnEvent),
        ) -> Result<RuntimeTurnCompletion, Self::Error> {
            Ok(self.completion.clone())
        }
        fn close(&self) -> Result<(), Self::Error> {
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
        let conversation = conversations.create_free("Teste", "gpt-5.6-terra").unwrap();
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
        let result = service.send(conversation.id(), "Pergunta", |_| {}).unwrap();
        assert_eq!(result.status, FreeChatTurnStatus::Completed);
        assert_eq!(result.assistant_message.unwrap().content(), "Resposta");
        assert_eq!(prompts.borrow().as_slice(), ["gpt-5.6-terra:Pergunta"]);
    }
    #[test]
    fn keeps_user_message_when_runtime_fails_before_a_final_response() {
        let conversations =
            ConversationService::new(SqliteConversationStore::open_in_memory().unwrap());
        let conversation = conversations.create_free("Teste", "gpt-5.6-sol").unwrap();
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
            service.send(conversation.id(), "Pergunta", |_| {}),
            Err(FreeChatUseCaseError::RuntimeFailed)
        ));
        assert_eq!(service.conversations.messages(conversation.id()).unwrap().len(), 1);
    }
}
