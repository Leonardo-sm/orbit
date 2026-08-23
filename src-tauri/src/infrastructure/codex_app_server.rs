use std::{
    ffi::OsString,
    io::{self, BufRead, BufReader, BufWriter, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use serde_json::{json, Value};

use crate::application::{
    InteractiveAgentSession, RuntimeThreadReference, RuntimeTurnCompletion, RuntimeTurnReference,
    RuntimeTurnState,
};

const MAX_MESSAGES_PER_RESPONSE: usize = 32;
const MAX_MESSAGES_PER_TURN: usize = 2_048;
const MAX_RESPONSE_LENGTH: usize = 16_000;

/// A line-delimited JSON-RPC transport owned by the native process layer.
pub trait JsonRpcLineTransport {
    fn write_json_line(&mut self, line: &str) -> io::Result<()>;
    fn read_json_line(&mut self, buffer: &mut String) -> io::Result<usize>;
    fn terminate(&mut self) -> io::Result<()>;
}

/// The persistent `codex app-server --stdio` child process.
pub struct CodexAppServerProcess {
    child: Child,
    stdin: BufWriter<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl CodexAppServerProcess {
    fn terminate(&mut self) -> Result<(), CodexAppServerError> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
            self.child.wait()?;
        }

        Ok(())
    }
}

impl Drop for CodexAppServerProcess {
    fn drop(&mut self) {
        let _ = self.terminate();
    }
}

impl JsonRpcLineTransport for CodexAppServerProcess {
    fn write_json_line(&mut self, line: &str) -> io::Result<()> {
        self.stdin.write_all(line.as_bytes())?;
        self.stdin.write_all(b"\n")?;
        self.stdin.flush()
    }

    fn read_json_line(&mut self, buffer: &mut String) -> io::Result<usize> {
        self.stdout.read_line(buffer)
    }

    fn terminate(&mut self) -> io::Result<()> {
        CodexAppServerProcess::terminate(self).map_err(|error| match error {
            CodexAppServerError::Io(error) => error,
            _ => io::Error::other("Não foi possível encerrar o App Server Codex."),
        })
    }
}

/// Creates fixed, local Codex App Server sessions.
pub struct CodexAppServerGateway {
    executable: OsString,
}

impl CodexAppServerGateway {
    /// Returns the executable name that is safe to spawn directly on the host platform.
    ///
    /// Windows installations can expose a Node.js shim named `codex` before the
    /// actual executable on `PATH`. `Command` must use the executable extension
    /// so it does not attempt to launch that non-native shim.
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

    /// Starts a fixed App Server process. Callers cannot supply program,
    /// command-line flags, shell syntax, or environment values.
    pub fn start(
        &self,
    ) -> Result<CodexAppServerClient<CodexAppServerProcess>, CodexAppServerError> {
        let mut command = Command::new(&self.executable);
        command
            .args(["app-server", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // stderr can contain provider diagnostics and must never be sent
            // to the WebView. Avoid a pipe that could block an active session.
            .stderr(Stdio::null());

        let mut child = command.spawn()?;
        let stdin = child.stdin.take().ok_or_else(|| {
            CodexAppServerError::Io(io::Error::other("O stdin do App Server não foi capturado."))
        })?;
        let stdout = child.stdout.take().ok_or_else(|| {
            CodexAppServerError::Io(io::Error::other("O stdout do App Server não foi capturado."))
        })?;

        Ok(CodexAppServerClient::new(CodexAppServerProcess {
            child,
            stdin: BufWriter::new(stdin),
            stdout: BufReader::new(stdout),
        }))
    }
}

/// JSON-RPC client that keeps protocol IDs and provider payloads native.
pub struct CodexAppServerClient<T> {
    transport: T,
    next_request_id: u64,
}

impl<T> CodexAppServerClient<T>
where
    T: JsonRpcLineTransport,
{
    #[must_use]
    pub fn new(transport: T) -> Self {
        Self { transport, next_request_id: 1 }
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, CodexAppServerError> {
        let request_id = self.next_request_id;
        self.next_request_id =
            self.next_request_id.checked_add(1).ok_or(CodexAppServerError::RequestIdExhausted)?;
        let request = json!({
            "jsonrpc": "2.0",
            "id": request_id,
            "method": method,
            "params": params,
        });
        self.write_message(&request)?;

        for _ in 0..MAX_MESSAGES_PER_RESPONSE {
            let message = self.read_message()?;
            let Some(response_id) = message.get("id").and_then(Value::as_u64) else {
                // Notifications belong to the future normalized-event stream.
                continue;
            };

            if response_id != request_id {
                continue;
            }
            if message.get("error").is_some() {
                return Err(CodexAppServerError::ProviderRejected);
            }

            return message.get("result").cloned().ok_or(CodexAppServerError::InvalidResponse);
        }

        Err(CodexAppServerError::ResponseTimeout)
    }

    fn notify(&mut self, method: &str) -> Result<(), CodexAppServerError> {
        self.write_message(&json!({ "jsonrpc": "2.0", "method": method }))
    }

    fn write_message(&mut self, message: &Value) -> Result<(), CodexAppServerError> {
        self.transport.write_json_line(&message.to_string())?;
        Ok(())
    }

    fn read_message(&mut self) -> Result<Value, CodexAppServerError> {
        let mut line = String::new();
        let bytes = self.transport.read_json_line(&mut line).map_err(|error| {
            if matches!(error.kind(), io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock) {
                CodexAppServerError::ResponseTimeout
            } else {
                CodexAppServerError::Io(error)
            }
        })?;

        if bytes == 0 {
            return Err(CodexAppServerError::EndOfStream);
        }

        serde_json::from_str(line.trim()).map_err(|_| CodexAppServerError::InvalidResponse)
    }
}

impl<T> InteractiveAgentSession for CodexAppServerClient<T>
where
    T: JsonRpcLineTransport,
{
    type Error = CodexAppServerError;

    fn initialize(&mut self) -> Result<(), Self::Error> {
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
        &mut self,
        working_directory: &Path,
    ) -> Result<RuntimeThreadReference, Self::Error> {
        let working_directory =
            working_directory.canonicalize().map_err(CodexAppServerError::Io)?;
        if !working_directory.is_dir() {
            return Err(CodexAppServerError::InvalidWorkingDirectory);
        }

        let response = self.request(
            "thread/start",
            json!({
                "cwd": working_directory.to_string_lossy(),
                "approvalPolicy": "untrusted",
                "approvalsReviewer": "user",
                "sandbox": "read-only",
                "developerInstructions": "This is a free exploration chat. Do not use tools, filesystem, shell, network, or make changes. Reply only in natural language.",
            }),
        )?;
        let thread_id = response
            .get("thread")
            .and_then(|thread| thread.get("id"))
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .ok_or(CodexAppServerError::InvalidResponse)?;
        Ok(RuntimeThreadReference::new(thread_id.to_owned()))
    }

    fn start_turn(
        &mut self,
        thread: &RuntimeThreadReference,
        prompt: &str,
    ) -> Result<RuntimeTurnReference, Self::Error> {
        if prompt.trim().is_empty() || prompt.len() > 20_000 {
            return Err(CodexAppServerError::InvalidTurnInput);
        }
        let response = self.request(
            "turn/start",
            json!({
                "threadId": thread.as_str(),
                "input": [{ "type": "text", "text": prompt }],
                "approvalPolicy": "untrusted",
                "approvalsReviewer": "user",
                "sandboxPolicy": { "type": "readOnly", "networkAccess": false },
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
        &mut self,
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
        &mut self,
        thread: &RuntimeThreadReference,
        turn: &RuntimeTurnReference,
    ) -> Result<RuntimeTurnCompletion, Self::Error> {
        let mut response = String::new();
        for _ in 0..MAX_MESSAGES_PER_TURN {
            let message = self.read_message()?;
            let Some(method) = message.get("method").and_then(Value::as_str) else {
                continue;
            };
            let params = message.get("params").unwrap_or(&Value::Null);
            if method == "agentMessage/delta" && notification_matches_turn(params, thread, turn) {
                if let Some(text) = params.get("delta").and_then(Value::as_str) {
                    if response.len().saturating_add(text.len()) > MAX_RESPONSE_LENGTH {
                        return Err(CodexAppServerError::ResponseTooLarge);
                    }
                    response.push_str(text);
                }
                continue;
            }
            if method == "item/completed" {
                if let Some(text) = completed_message_text(params) {
                    if response.len().saturating_add(text.len()) > MAX_RESPONSE_LENGTH {
                        return Err(CodexAppServerError::ResponseTooLarge);
                    }
                    response.push_str(text);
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

    fn close(&mut self) -> Result<(), Self::Error> {
        self.transport.terminate()?;
        Ok(())
    }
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
            Self::Io(_) => "Não foi possível comunicar com o App Server Codex.",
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
    use std::{collections::VecDeque, io};

    use serde_json::Value;

    use crate::application::{InteractiveAgentSession, RuntimeThreadReference, RuntimeTurnState};

    use super::{CodexAppServerClient, CodexAppServerError, JsonRpcLineTransport};

    struct FakeTransport {
        reads: VecDeque<Result<String, io::ErrorKind>>,
        writes: Vec<String>,
        terminated: bool,
    }

    impl FakeTransport {
        fn with_reads(
            reads: impl IntoIterator<Item = Result<&'static str, io::ErrorKind>>,
        ) -> Self {
            Self {
                reads: reads.into_iter().map(|item| item.map(str::to_owned)).collect(),
                writes: Vec::new(),
                terminated: false,
            }
        }
    }

    impl JsonRpcLineTransport for FakeTransport {
        fn write_json_line(&mut self, line: &str) -> io::Result<()> {
            self.writes.push(line.to_owned());
            Ok(())
        }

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

        fn terminate(&mut self) -> io::Result<()> {
            self.terminated = true;
            Ok(())
        }
    }

    #[test]
    fn completes_handshake_and_ignores_unrelated_notifications() {
        let transport = FakeTransport::with_reads([
            Ok(r#"{"jsonrpc":"2.0","method":"thread/started"}"#),
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
        ]);
        let mut client = CodexAppServerClient::new(transport);

        client.initialize().expect("handshake should succeed");

        let writes = &client.transport.writes;
        assert_eq!(writes.len(), 2);
        let initialize: Value = serde_json::from_str(&writes[0]).expect("valid request JSON");
        assert_eq!(initialize["id"], 1);
        assert_eq!(initialize["method"], "initialize");
        let initialized: Value = serde_json::from_str(&writes[1]).expect("valid notification JSON");
        assert_eq!(initialized["method"], "initialized");
        assert!(initialized.get("id").is_none());
    }

    #[test]
    fn ignores_out_of_order_responses_until_its_matching_id_arrives() {
        let transport = FakeTransport::with_reads([
            Ok(r#"{"jsonrpc":"2.0","id":99,"result":{}}"#),
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
        ]);
        let mut client = CodexAppServerClient::new(transport);

        client.initialize().expect("matching response should succeed");
    }

    #[test]
    fn starts_a_thread_without_exposing_the_provider_response() {
        let transport = FakeTransport::with_reads([Ok(
            r#"{"jsonrpc":"2.0","id":1,"result":{"thread":{"id":"provider-private-id"}}}"#,
        )]);
        let mut client = CodexAppServerClient::new(transport);
        let working_directory = std::env::current_dir().expect("current directory should exist");

        let thread = client.start_thread(&working_directory).expect("thread start should succeed");

        let request: Value =
            serde_json::from_str(&client.transport.writes[0]).expect("valid request JSON");
        assert_eq!(request["method"], "thread/start");
        assert!(request["params"]["cwd"].is_string());
        assert_eq!(thread.as_str(), "provider-private-id");
    }

    #[test]
    fn collects_only_the_final_agent_message_for_a_completed_turn() {
        let transport = FakeTransport::with_reads([
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{"turn":{"id":"turn-private"}}}"#),
            Ok(
                r#"{"jsonrpc":"2.0","method":"item/completed","params":{"item":{"type":"agent_message","text":"Resposta segura"}}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"turn/completed","params":{"threadId":"thread-private","turn":{"id":"turn-private","status":"completed"}}}"#,
            ),
        ]);
        let mut client = CodexAppServerClient::new(transport);
        let thread = RuntimeThreadReference::new("thread-private".to_owned());
        let turn = client.start_turn(&thread, "Pergunta").expect("turn should start");

        let completion = client.wait_for_turn(&thread, &turn).expect("turn should complete");

        assert_eq!(completion.state, RuntimeTurnState::Completed);
        assert_eq!(completion.response.as_deref(), Some("Resposta segura"));
    }

    #[test]
    fn collects_v2_agent_message_deltas_for_the_terminal_response() {
        let transport = FakeTransport::with_reads([
            Ok(r#"{"jsonrpc":"2.0","id":1,"result":{"turn":{"id":"turn-private"}}}"#),
            Ok(
                r#"{"jsonrpc":"2.0","method":"agentMessage/delta","params":{"threadId":"thread-private","turnId":"turn-private","delta":"Resposta "}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"agentMessage/delta","params":{"threadId":"thread-private","turnId":"turn-private","delta":"final"}}"#,
            ),
            Ok(
                r#"{"jsonrpc":"2.0","method":"turn/completed","params":{"threadId":"thread-private","turn":{"id":"turn-private","status":"completed"}}}"#,
            ),
        ]);
        let mut client = CodexAppServerClient::new(transport);
        let thread = RuntimeThreadReference::new("thread-private".to_owned());
        let turn = client.start_turn(&thread, "Pergunta").expect("turn should start");
        let completion = client.wait_for_turn(&thread, &turn).expect("turn should complete");
        assert_eq!(completion.response.as_deref(), Some("Resposta final"));
    }

    #[test]
    fn reports_end_of_stream_as_a_safe_recoverable_error() {
        let transport = FakeTransport::with_reads([]);
        let mut client = CodexAppServerClient::new(transport);

        assert!(matches!(client.initialize(), Err(CodexAppServerError::EndOfStream)));
    }

    #[test]
    fn maps_transport_timeouts_without_exposing_io_details() {
        let transport = FakeTransport::with_reads([Err(io::ErrorKind::TimedOut)]);
        let mut client = CodexAppServerClient::new(transport);

        assert!(matches!(client.initialize(), Err(CodexAppServerError::ResponseTimeout)));
    }

    #[test]
    fn close_terminates_the_underlying_transport() {
        let transport = FakeTransport::with_reads([]);
        let mut client = CodexAppServerClient::new(transport);

        client.close().expect("close should terminate transport");

        assert!(client.transport.terminated);
    }
}
