use std::{
    collections::HashMap,
    ffi::OsString,
    io::{self, BufRead, BufReader, BufWriter, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver},
        Arc, Condvar, Mutex,
    },
    thread::{self, JoinHandle},
};

use serde_json::{json, Value};

use crate::application::{
    InteractiveAgentSession, RuntimeAccess, RuntimeThreadReference, RuntimeTurnCompletion,
    RuntimeTurnEvent, RuntimeTurnReference, RuntimeTurnState,
};

const MAX_MESSAGES_PER_TURN: usize = 2_048;
const MAX_RESPONSE_LENGTH: usize = 16_000;
const MAX_REASONING_SUMMARY_LENGTH: usize = 16_000;

pub trait JsonRpcLineWriter: Send + 'static {
    fn write_json_line(&mut self, line: &str) -> io::Result<()>;
    fn terminate(&mut self) -> io::Result<()>;
}

pub trait JsonRpcLineReader: Send + 'static {
    fn read_json_line(&mut self, buffer: &mut String) -> io::Result<usize>;
}

/// Writable process half. A dedicated reader thread owns stdout so interrupt
/// requests can be sent while a turn is producing notifications.
pub struct CodexAppServerProcess {
    child: Arc<Mutex<Child>>,
    stdin: BufWriter<ChildStdin>,
}

impl CodexAppServerProcess {
    fn stop_child(&mut self) -> io::Result<()> {
        let mut child = self.child.lock().map_err(|_| io::Error::other("process unavailable"))?;
        if child.try_wait()?.is_none() {
            child.kill()?;
            child.wait()?;
        }
        Ok(())
    }
}

impl Drop for CodexAppServerProcess {
    fn drop(&mut self) {
        let _ = self.stop_child();
    }
}

impl JsonRpcLineWriter for CodexAppServerProcess {
    fn write_json_line(&mut self, line: &str) -> io::Result<()> {
        self.stdin.write_all(line.as_bytes())?;
        self.stdin.write_all(b"\n")?;
        self.stdin.flush()
    }

    fn terminate(&mut self) -> io::Result<()> {
        self.stop_child()
    }
}

impl JsonRpcLineReader for BufReader<ChildStdout> {
    fn read_json_line(&mut self, buffer: &mut String) -> io::Result<usize> {
        self.read_line(buffer)
    }
}

pub struct CodexAppServerGateway {
    executable: OsString,
}

impl CodexAppServerGateway {
    #[must_use]
    pub const fn default_executable() -> &'static str {
        if cfg!(target_os = "windows") {
            "codex.cmd"
        } else {
            "codex"
        }
    }

    #[must_use]
    pub fn new(executable: impl Into<OsString>) -> Self {
        Self { executable: executable.into() }
    }

    pub fn start(
        &self,
    ) -> Result<CodexAppServerClient<CodexAppServerProcess>, CodexAppServerError> {
        let mut command = Command::new(&self.executable);
        command
            .args(["app-server", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let mut child = command.spawn()?;
        let stdin = child.stdin.take().ok_or_else(|| {
            CodexAppServerError::Io(io::Error::other("O stdin do App Server não foi capturado."))
        })?;
        let stdout = child.stdout.take().ok_or_else(|| {
            CodexAppServerError::Io(io::Error::other("O stdout do App Server não foi capturado."))
        })?;
        let child = Arc::new(Mutex::new(child));
        let writer = CodexAppServerProcess { child, stdin: BufWriter::new(stdin) };
        Ok(CodexAppServerClient::new(writer, BufReader::new(stdout)))
    }
}

#[derive(Debug, Clone, Copy)]
enum ReaderFailure {
    EndOfStream,
    InvalidResponse,
    Io,
    ResponseTimeout,
}

#[derive(Default)]
struct ReaderState {
    failure: Option<ReaderFailure>,
    responses: HashMap<u64, Value>,
}

struct SharedReaderState {
    inner: Mutex<ReaderState>,
    ready: Condvar,
}

/// Concurrent JSON-RPC client. Responses are correlated by request ID and
/// notifications stay ordered on a separate queue for the active turn.
pub struct CodexAppServerClient<W: JsonRpcLineWriter> {
    next_request_id: AtomicU64,
    notifications: Mutex<Receiver<Value>>,
    reader: Mutex<Option<JoinHandle<()>>>,
    reader_state: Arc<SharedReaderState>,
    writer: Mutex<W>,
}

impl<W: JsonRpcLineWriter> CodexAppServerClient<W> {
    #[must_use]
    pub fn new<R: JsonRpcLineReader>(writer: W, mut reader: R) -> Self {
        let reader_state = Arc::new(SharedReaderState {
            inner: Mutex::new(ReaderState::default()),
            ready: Condvar::new(),
        });
        let thread_state = Arc::clone(&reader_state);
        let (notification_sender, notification_receiver) = mpsc::channel();
        let reader_handle = thread::spawn(move || loop {
            let mut line = String::new();
            let value = match reader.read_json_line(&mut line) {
                Ok(0) => {
                    set_reader_failure(&thread_state, ReaderFailure::EndOfStream);
                    break;
                }
                Ok(_) => match serde_json::from_str::<Value>(line.trim()) {
                    Ok(value) => value,
                    Err(_) => {
                        set_reader_failure(&thread_state, ReaderFailure::InvalidResponse);
                        break;
                    }
                },
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
                {
                    set_reader_failure(&thread_state, ReaderFailure::ResponseTimeout);
                    break;
                }
                Err(_) => {
                    set_reader_failure(&thread_state, ReaderFailure::Io);
                    break;
                }
            };

            if let Some(response_id) = value.get("id").and_then(Value::as_u64) {
                if let Ok(mut state) = thread_state.inner.lock() {
                    state.responses.insert(response_id, value);
                    thread_state.ready.notify_all();
                }
            } else if notification_sender.send(value).is_err() {
                break;
            }
        });

        Self {
            next_request_id: AtomicU64::new(1),
            notifications: Mutex::new(notification_receiver),
            reader: Mutex::new(Some(reader_handle)),
            reader_state,
            writer: Mutex::new(writer),
        }
    }

    fn request(&self, method: &str, params: Value) -> Result<Value, CodexAppServerError> {
        let request_id = self
            .next_request_id
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
            .map_err(|_| CodexAppServerError::RequestIdExhausted)?;
        self.write_message(&json!({
            "jsonrpc": "2.0",
            "id": request_id,
            "method": method,
            "params": params,
        }))?;

        let mut state =
            self.reader_state.inner.lock().map_err(|_| CodexAppServerError::Unavailable)?;
        loop {
            if let Some(message) = state.responses.remove(&request_id) {
                if message.get("error").is_some() {
                    return Err(CodexAppServerError::ProviderRejected);
                }
                return message.get("result").cloned().ok_or(CodexAppServerError::InvalidResponse);
            }
            if let Some(failure) = state.failure {
                return Err(reader_failure(failure));
            }
            state = self
                .reader_state
                .ready
                .wait(state)
                .map_err(|_| CodexAppServerError::Unavailable)?;
        }
    }

    fn notify(&self, method: &str) -> Result<(), CodexAppServerError> {
        self.write_message(&json!({ "jsonrpc": "2.0", "method": method }))
    }

    fn write_message(&self, message: &Value) -> Result<(), CodexAppServerError> {
        self.writer
            .lock()
            .map_err(|_| CodexAppServerError::Unavailable)?
            .write_json_line(&message.to_string())?;
        Ok(())
    }

    fn read_notification(&self) -> Result<Value, CodexAppServerError> {
        self.notifications.lock().map_err(|_| CodexAppServerError::Unavailable)?.recv().map_err(
            |_| {
                let failure = self
                    .reader_state
                    .inner
                    .lock()
                    .ok()
                    .and_then(|state| state.failure)
                    .unwrap_or(ReaderFailure::EndOfStream);
                reader_failure(failure)
            },
        )
    }

    fn close_internal(&self) -> Result<(), CodexAppServerError> {
        self.writer.lock().map_err(|_| CodexAppServerError::Unavailable)?.terminate()?;
        if let Some(handle) =
            self.reader.lock().map_err(|_| CodexAppServerError::Unavailable)?.take()
        {
            let _ = handle.join();
        }
        Ok(())
    }
}

impl<W: JsonRpcLineWriter> Drop for CodexAppServerClient<W> {
    fn drop(&mut self) {
        let _ = self.close_internal();
    }
}

impl<W: JsonRpcLineWriter> InteractiveAgentSession for CodexAppServerClient<W> {
    type Error = CodexAppServerError;

    fn initialize(&self) -> Result<(), Self::Error> {
        self.request(
            "initialize",
            json!({
                "clientInfo": { "name": "Orbit", "version": env!("CARGO_PKG_VERSION") },
                "capabilities": { "optOutNotificationMethods": [] },
            }),
        )?;
        self.notify("initialized")
    }

    fn start_thread(
        &self,
        working_directory: &Path,
    ) -> Result<RuntimeThreadReference, Self::Error> {
        self.start_thread_with_access(working_directory, RuntimeAccess::ReadOnly)
    }

    fn start_thread_with_access(
        &self,
        working_directory: &Path,
        access: RuntimeAccess,
    ) -> Result<RuntimeThreadReference, Self::Error> {
        let working_directory =
            working_directory.canonicalize().map_err(CodexAppServerError::Io)?;
        if !working_directory.is_dir() {
            return Err(CodexAppServerError::InvalidWorkingDirectory);
        }
        let (sandbox, developer_instructions) = match access {
            RuntimeAccess::ReadOnly => (
                "read-only",
                "Inspect the repository without changing files, running network operations, or writing to the checkout.",
            ),
            RuntimeAccess::WorkspaceWrite => (
                "workspace-write",
                "Work only inside this isolated Git worktree. Ask for approval for sensitive commands or external effects.",
            ),
        };
        let response = self.request(
            "thread/start",
            json!({
                "cwd": working_directory.to_string_lossy(),
                "approvalPolicy": "untrusted",
                "approvalsReviewer": "user",
                "sandbox": sandbox,
                "developerInstructions": developer_instructions,
            }),
        )?;
        let thread_id = response
            .get("thread")
            .and_then(|thread| thread.get("id"))
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .ok_or(CodexAppServerError::InvalidResponse)?;
        Ok(RuntimeThreadReference::with_access(thread_id.to_owned(), access))
    }

    fn start_turn(
        &self,
        thread: &RuntimeThreadReference,
        prompt: &str,
        model_id: &str,
    ) -> Result<RuntimeTurnReference, Self::Error> {
        if prompt.trim().is_empty() || prompt.len() > 20_000 {
            return Err(CodexAppServerError::InvalidTurnInput);
        }
        let sandbox_policy = match thread.access() {
            RuntimeAccess::ReadOnly => json!({ "type": "readOnly", "networkAccess": false }),
            RuntimeAccess::WorkspaceWrite => {
                json!({ "type": "workspaceWrite", "networkAccess": false })
            }
        };
        let response = self.request(
            "turn/start",
            json!({
                "threadId": thread.as_str(),
                "input": [{ "type": "text", "text": prompt }],
                "approvalPolicy": "untrusted",
                "approvalsReviewer": "user",
                "sandboxPolicy": sandbox_policy,
                "summary": "concise",
                "model": model_id,
            }),
        )?;
        let turn_id = response
            .get("turn")
            .and_then(|turn| turn.get("id"))
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .ok_or(CodexAppServerError::InvalidResponse)?;
        Ok(RuntimeTurnReference::new(turn_id.to_owned()))
    }

    fn interrupt_turn(
        &self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
    ) -> Result<(), Self::Error> {
        self.request(
            "turn/interrupt",
            json!({ "threadId": thread.as_str(), "turnId": turn.as_str() }),
        )?;
        Ok(())
    }

    fn wait_for_turn(
        &self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
        on_event: &mut dyn FnMut(RuntimeTurnEvent),
    ) -> Result<RuntimeTurnCompletion, Self::Error> {
        let mut response = String::new();
        let mut reasoning_summary_length = 0usize;
        for _ in 0..MAX_MESSAGES_PER_TURN {
            let message = self.read_notification()?;
            let Some(method) = message.get("method").and_then(Value::as_str) else {
                continue;
            };
            let params = message.get("params").unwrap_or(&Value::Null);

            if matches!(method, "item/agentMessage/delta" | "agentMessage/delta")
                && notification_matches_turn(params, thread, turn)
            {
                if let Some(delta) = params.get("delta").and_then(Value::as_str) {
                    append_with_limit(&mut response, delta, MAX_RESPONSE_LENGTH)?;
                    on_event(RuntimeTurnEvent::ResponseDelta(delta.to_owned()));
                }
                continue;
            }

            if method == "item/reasoning/summaryTextDelta"
                && notification_matches_turn(params, thread, turn)
            {
                if let Some(delta) = params.get("delta").and_then(Value::as_str) {
                    reasoning_summary_length = reasoning_summary_length.saturating_add(delta.len());
                    if reasoning_summary_length > MAX_REASONING_SUMMARY_LENGTH {
                        return Err(CodexAppServerError::ResponseTooLarge);
                    }
                    on_event(RuntimeTurnEvent::ReasoningSummaryDelta(delta.to_owned()));
                }
                continue;
            }

            if method == "item/completed" && notification_belongs_to_turn(params, thread, turn) {
                if let Some(text) = completed_message_text(params) {
                    if response.is_empty() {
                        append_with_limit(&mut response, text, MAX_RESPONSE_LENGTH)?;
                        on_event(RuntimeTurnEvent::ResponseDelta(text.to_owned()));
                    } else if text.starts_with(&response) {
                        if text.len() > MAX_RESPONSE_LENGTH {
                            return Err(CodexAppServerError::ResponseTooLarge);
                        }
                        response.clear();
                        response.push_str(text);
                    }
                }
                continue;
            }

            if method == "turn/completed" && notification_matches_turn(params, thread, turn) {
                let state = match params
                    .get("turn")
                    .and_then(|value| value.get("status"))
                    .and_then(Value::as_str)
                {
                    Some("completed") => RuntimeTurnState::Completed,
                    Some("interrupted") | Some("cancelled") => RuntimeTurnState::Interrupted,
                    _ => RuntimeTurnState::Failed,
                };
                return Ok(RuntimeTurnCompletion {
                    state,
                    response: (!response.is_empty()).then_some(response),
                });
            }
        }
        Err(CodexAppServerError::ResponseTimeout)
    }

    fn close(&self) -> Result<(), Self::Error> {
        self.close_internal()
    }
}

fn set_reader_failure(state: &SharedReaderState, failure: ReaderFailure) {
    if let Ok(mut inner) = state.inner.lock() {
        inner.failure = Some(failure);
        state.ready.notify_all();
    }
}

fn reader_failure(failure: ReaderFailure) -> CodexAppServerError {
    match failure {
        ReaderFailure::EndOfStream => CodexAppServerError::EndOfStream,
        ReaderFailure::InvalidResponse => CodexAppServerError::InvalidResponse,
        ReaderFailure::Io => CodexAppServerError::Io(io::Error::other("reader unavailable")),
        ReaderFailure::ResponseTimeout => CodexAppServerError::ResponseTimeout,
    }
}

fn append_with_limit(
    target: &mut String,
    value: &str,
    limit: usize,
) -> Result<(), CodexAppServerError> {
    if target.len().saturating_add(value.len()) > limit {
        return Err(CodexAppServerError::ResponseTooLarge);
    }
    target.push_str(value);
    Ok(())
}

fn notification_matches_turn(
    params: &Value,
    thread: &RuntimeThreadReference,
    turn: &RuntimeTurnReference,
) -> bool {
    let thread_id = params
        .get("threadId")
        .or_else(|| params.get("thread").and_then(|value| value.get("id")))
        .and_then(Value::as_str);
    let turn_id = params
        .get("turnId")
        .or_else(|| params.get("turn").and_then(|value| value.get("id")))
        .and_then(Value::as_str);
    thread_id == Some(thread.as_str()) && turn_id == Some(turn.as_str())
}

fn notification_belongs_to_turn(
    params: &Value,
    thread: &RuntimeThreadReference,
    turn: &RuntimeTurnReference,
) -> bool {
    let has_identity = params.get("threadId").is_some()
        || params.get("turnId").is_some()
        || params.get("thread").is_some()
        || params.get("turn").is_some();
    !has_identity || notification_matches_turn(params, thread, turn)
}

fn completed_message_text(params: &Value) -> Option<&str> {
    let item = params.get("item")?;
    let item_type = item.get("type").and_then(Value::as_str)?;
    if !matches!(item_type, "agent_message" | "agentMessage") {
        return None;
    }
    item.get("text")
        .or_else(|| item.get("content"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

#[derive(Debug)]
pub enum CodexAppServerError {
    EndOfStream,
    InvalidResponse,
    InvalidWorkingDirectory,
    InvalidTurnInput,
    Io(io::Error),
    ProviderRejected,
    RequestIdExhausted,
    ResponseTimeout,
    ResponseTooLarge,
    Unavailable,
}

impl From<io::Error> for CodexAppServerError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl std::fmt::Display for CodexAppServerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::EndOfStream => "A sessão Codex foi encerrada. Tente novamente.",
            Self::InvalidResponse => "O App Server Codex enviou uma resposta inválida.",
            Self::InvalidWorkingDirectory => "O diretório da sessão não é válido.",
            Self::InvalidTurnInput => "A solicitação para a sessão Codex não é válida.",
            Self::Io(_) | Self::Unavailable => "Não foi possível comunicar com o App Server Codex.",
            Self::ProviderRejected => "O App Server Codex recusou a solicitação.",
            Self::RequestIdExhausted => "A sessão Codex precisa ser reiniciada.",
            Self::ResponseTimeout => "O App Server Codex não respondeu a tempo.",
            Self::ResponseTooLarge => "A resposta do App Server Codex excedeu o limite seguro.",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for CodexAppServerError {}

#[cfg(test)]
mod tests {
    use std::{
        collections::VecDeque,
        io,
        sync::{Arc, Condvar, Mutex},
    };

    use serde_json::Value;

    use crate::application::{
        InteractiveAgentSession, RuntimeAccess, RuntimeThreadReference, RuntimeTurnEvent,
        RuntimeTurnState,
    };

    use super::{CodexAppServerClient, CodexAppServerError, JsonRpcLineReader, JsonRpcLineWriter};

    #[derive(Default)]
    struct FakeState {
        terminated: bool,
        writes: Vec<String>,
    }

    struct FakeWriter(Arc<Mutex<FakeState>>);

    impl JsonRpcLineWriter for FakeWriter {
        fn write_json_line(&mut self, line: &str) -> io::Result<()> {
            self.0.lock().unwrap().writes.push(line.to_owned());
            Ok(())
        }

        fn terminate(&mut self) -> io::Result<()> {
            self.0.lock().unwrap().terminated = true;
            Ok(())
        }
    }

    struct FakeReader {
        reads: VecDeque<Result<String, io::ErrorKind>>,
    }

    impl JsonRpcLineReader for FakeReader {
        fn read_json_line(&mut self, buffer: &mut String) -> io::Result<usize> {
            match self.reads.pop_front() {
                Some(Ok(line)) => {
                    buffer.push_str(&line);
                    Ok(line.len())
                }
                Some(Err(kind)) => Err(io::Error::from(kind)),
                None => Ok(0),
            }
        }
    }

    fn client(
        reads: impl IntoIterator<Item = Result<&'static str, io::ErrorKind>>,
    ) -> (CodexAppServerClient<FakeWriter>, Arc<Mutex<FakeState>>) {
        let state = Arc::new(Mutex::new(FakeState::default()));
        let reader =
            FakeReader { reads: reads.into_iter().map(|item| item.map(str::to_owned)).collect() };
        (CodexAppServerClient::new(FakeWriter(Arc::clone(&state)), reader), state)
    }

    #[test]
    fn completes_handshake_and_keeps_notifications_for_the_turn_stream() {
        let (client, state) = client([
            Ok(r#"{"jsonrpc":"2.0","method":"thread/started"}"#),
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
        ]);
        client.initialize().unwrap();
        let writes = &state.lock().unwrap().writes;
        assert_eq!(writes.len(), 2);
        let initialize: Value = serde_json::from_str(&writes[0]).unwrap();
        assert_eq!(initialize["method"], "initialize");
    }

    #[test]
    fn starts_an_isolated_worktree_thread_with_workspace_write_policy() {
        let (client, state) =
            client([Ok(r#"{"jsonrpc":"2.0","id":1,"result":{"thread":{"id":"thread-private"}}}"#)]);
        let working_directory = std::env::current_dir().expect("current directory");

        let thread = client
            .start_thread_with_access(&working_directory, RuntimeAccess::WorkspaceWrite)
            .expect("workspace-write thread");

        assert_eq!(thread.access(), RuntimeAccess::WorkspaceWrite);
        let request: Value = serde_json::from_str(&state.lock().unwrap().writes[0]).unwrap();
        assert_eq!(request["params"]["sandbox"], "workspace-write");
    }

    #[test]
    fn streams_reasoning_and_current_v2_agent_message_deltas() {
        let (client, state) = client([
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{"turn":{"id":"turn-private"}}}"#),
            Ok(
                r#"{"jsonrpc":"2.0","method":"item/reasoning/summaryTextDelta","params":{"threadId":"thread-private","turnId":"turn-private","itemId":"reasoning","summaryIndex":0,"delta":"Analisando"}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"item/agentMessage/delta","params":{"threadId":"thread-private","turnId":"turn-private","itemId":"message","delta":"Resposta "}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"item/agentMessage/delta","params":{"threadId":"thread-private","turnId":"turn-private","itemId":"message","delta":"final"}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"item/completed","params":{"threadId":"thread-private","turnId":"turn-private","item":{"type":"agentMessage","text":"Resposta final"}}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"turn/completed","params":{"threadId":"thread-private","turn":{"id":"turn-private","status":"completed"}}}"#,
            ),
        ]);
        let thread = RuntimeThreadReference::new("thread-private".to_owned());
        let turn = client.start_turn(&thread, "Pergunta", "gpt-5.6-sol").unwrap();
        let turn_request: Value = serde_json::from_str(&state.lock().unwrap().writes[0]).unwrap();
        assert_eq!(turn_request["params"]["model"], "gpt-5.6-sol");
        let mut events = Vec::new();
        let completion =
            client.wait_for_turn(&thread, &turn, &mut |event| events.push(event)).unwrap();
        assert_eq!(completion.response.as_deref(), Some("Resposta final"));
        assert_eq!(
            events,
            [
                RuntimeTurnEvent::ReasoningSummaryDelta("Analisando".into()),
                RuntimeTurnEvent::ResponseDelta("Resposta ".into()),
                RuntimeTurnEvent::ResponseDelta("final".into()),
            ]
        );
    }

    #[test]
    fn uses_completed_message_as_a_non_duplicating_fallback() {
        let (client, _) = client([
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{"turn":{"id":"turn-private"}}}"#),
            Ok(
                r#"{"jsonrpc":"2.0","method":"item/completed","params":{"item":{"type":"agent_message","text":"Resposta segura"}}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"turn/completed","params":{"threadId":"thread-private","turn":{"id":"turn-private","status":"completed"}}}"#,
            ),
        ]);
        let thread = RuntimeThreadReference::new("thread-private".to_owned());
        let turn = client.start_turn(&thread, "Pergunta", "gpt-5.6-sol").unwrap();
        let mut events = Vec::new();
        let completion =
            client.wait_for_turn(&thread, &turn, &mut |event| events.push(event)).unwrap();
        assert_eq!(completion.response.as_deref(), Some("Resposta segura"));
        assert_eq!(events, [RuntimeTurnEvent::ResponseDelta("Resposta segura".into())]);
    }

    #[test]
    fn maps_reader_timeouts_without_exposing_io_details() {
        let (client, _) = client([Err(io::ErrorKind::TimedOut)]);
        assert!(matches!(client.initialize(), Err(CodexAppServerError::ResponseTimeout)));
    }

    #[test]
    fn close_terminates_the_underlying_process() {
        let (client, state) = client([]);
        client.close().unwrap();
        assert!(state.lock().unwrap().terminated);
    }

    #[derive(Default)]
    struct ConcurrentIoState {
        reads: VecDeque<String>,
        terminated: bool,
    }

    struct ConcurrentWriter(Arc<(Mutex<ConcurrentIoState>, Condvar)>);

    impl JsonRpcLineWriter for ConcurrentWriter {
        fn write_json_line(&mut self, line: &str) -> io::Result<()> {
            let request: Value = serde_json::from_str(line).unwrap();
            if request["method"] == "turn/interrupt" {
                let request_id = request["id"].as_u64().unwrap();
                let (state, ready) = &*self.0;
                let mut state = state.lock().unwrap();
                state
                    .reads
                    .push_back(format!(r#"{{"jsonrpc":"2.0","id":{request_id},"result":{{}}}}"#));
                state.reads.push_back(
                    r#"{"jsonrpc":"2.0","method":"turn/completed","params":{"threadId":"thread-private","turn":{"id":"turn-private","status":"interrupted"}}}"#
                        .to_owned(),
                );
                ready.notify_all();
            }
            Ok(())
        }

        fn terminate(&mut self) -> io::Result<()> {
            let (state, ready) = &*self.0;
            state.lock().unwrap().terminated = true;
            ready.notify_all();
            Ok(())
        }
    }

    struct ConcurrentReader(Arc<(Mutex<ConcurrentIoState>, Condvar)>);

    impl JsonRpcLineReader for ConcurrentReader {
        fn read_json_line(&mut self, buffer: &mut String) -> io::Result<usize> {
            let (state, ready) = &*self.0;
            let mut state = state.lock().unwrap();
            loop {
                if let Some(line) = state.reads.pop_front() {
                    buffer.push_str(&line);
                    return Ok(line.len());
                }
                if state.terminated {
                    return Ok(0);
                }
                state = ready.wait(state).unwrap();
            }
        }
    }

    #[test]
    fn interrupts_while_the_turn_reader_is_waiting() {
        let io = Arc::new((
            Mutex::new(ConcurrentIoState {
                reads: VecDeque::from([
                    r#"{"jsonrpc":"2.0","id":1,"result":{"turn":{"id":"turn-private"}}}"#
                        .to_owned(),
                ]),
                terminated: false,
            }),
            Condvar::new(),
        ));
        let client = CodexAppServerClient::new(
            ConcurrentWriter(Arc::clone(&io)),
            ConcurrentReader(Arc::clone(&io)),
        );
        let thread = RuntimeThreadReference::new("thread-private".to_owned());
        let turn = client.start_turn(&thread, "Pergunta", "gpt-5.6-sol").unwrap();

        std::thread::scope(|scope| {
            let waiting =
                scope.spawn(|| client.wait_for_turn(&thread, &turn, &mut |_| {}).unwrap());
            client.interrupt_turn(&thread, &turn).unwrap();
            assert_eq!(waiting.join().unwrap().state, RuntimeTurnState::Interrupted);
        });
    }
}
