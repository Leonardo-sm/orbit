use std::io;

use serde_json::Value;

use crate::events::{
    ExecutionActivity, ExecutionActivityPhase, ExecutionDiagnostic, ExecutionEvent,
    ExecutionEventKind,
};

/// Parses the JSONL protocol emitted by `codex exec --json` into Orbit events.
///
/// Raw provider payloads remain inside the native layer. In particular, agent
/// text, shell commands, paths, and transport errors do not cross this boundary.
pub struct CodexJsonlEventNormalizer;

impl CodexJsonlEventNormalizer {
    pub fn normalize(line: &str) -> Result<Option<ExecutionEvent>, CodexJsonlError> {
        let payload: Value =
            serde_json::from_str(line).map_err(|_| CodexJsonlError::MalformedEvent)?;
        let event_type =
            payload.get("type").and_then(Value::as_str).ok_or(CodexJsonlError::MalformedEvent)?;

        let event = match event_type {
            "thread.started" => Some(ExecutionEvent::new(ExecutionEventKind::Created)),
            "turn.started" => Some(ExecutionEvent::new(ExecutionEventKind::Running)),
            "turn.completed" => Some(ExecutionEvent::new(ExecutionEventKind::Completed)),
            "turn.failed" => Some(ExecutionEvent::new(ExecutionEventKind::Failed)),
            "error" => Some(ExecutionEvent::new(ExecutionEventKind::Diagnostic(
                ExecutionDiagnostic::RuntimeUnavailable,
            ))),
            "item.started" => activity_event(&payload, ExecutionActivityPhase::Started),
            "item.completed" => activity_event(&payload, ExecutionActivityPhase::Completed),
            _ => None,
        };

        Ok(event)
    }
}

fn activity_event(payload: &Value, phase: ExecutionActivityPhase) -> Option<ExecutionEvent> {
    let kind = payload
        .get("item")
        .and_then(|item| item.get("type"))
        .and_then(Value::as_str)
        .map(normalize_activity_kind)?;

    Some(ExecutionEvent::new(ExecutionEventKind::Activity(ExecutionActivity::new(phase, kind))))
}

fn normalize_activity_kind(kind: &str) -> &'static str {
    match kind {
        "agent_message" => "agent_message",
        "reasoning" => "reasoning",
        "command_execution" => "command_execution",
        "file_change" => "file_change",
        "mcp_tool_call" => "mcp_tool_call",
        "web_search" => "web_search",
        "plan" => "plan",
        "error" => "error",
        _ => "other",
    }
}

/// A narrow port used to test stream consumption without launching Codex.
pub trait JsonlWorkerProcess {
    fn read_jsonl_line(&mut self, buffer: &mut String) -> io::Result<usize>;
    fn terminate(&mut self) -> io::Result<()>;
}

/// Reads a worker stream until a terminal event or EOF and returns only
/// normalized Orbit events.
pub fn collect_normalized_events(
    process: &mut impl JsonlWorkerProcess,
) -> Result<Vec<ExecutionEvent>, CodexJsonlError> {
    let mut events = Vec::new();
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read =
            process.read_jsonl_line(&mut line).map_err(|_| CodexJsonlError::StreamReadFailed)?;

        if bytes_read == 0 {
            return Ok(events);
        }

        if let Some(event) = CodexJsonlEventNormalizer::normalize(line.trim_end())? {
            let is_terminal = event.is_terminal();
            events.push(event);

            if is_terminal {
                return Ok(events);
            }
        }
    }
}

/// Cancels a worker through the narrow process port.
pub fn cancel_worker(process: &mut impl JsonlWorkerProcess) -> Result<(), CodexJsonlError> {
    process.terminate().map_err(|_| CodexJsonlError::TerminationFailed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexJsonlError {
    MalformedEvent,
    StreamReadFailed,
    TerminationFailed,
}

impl std::fmt::Display for CodexJsonlError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MalformedEvent => formatter.write_str("O worker enviou um evento inválido."),
            Self::StreamReadFailed => {
                formatter.write_str("Não foi possível ler os eventos do worker.")
            }
            Self::TerminationFailed => {
                formatter.write_str("Não foi possível interromper o worker.")
            }
        }
    }
}

impl std::error::Error for CodexJsonlError {}

#[cfg(test)]
mod tests {
    use std::{collections::VecDeque, io};

    use super::{cancel_worker, collect_normalized_events, CodexJsonlError, JsonlWorkerProcess};
    use crate::events::{ExecutionActivityPhase, ExecutionDiagnostic, ExecutionEventKind};

    struct FakeWorkerProcess {
        lines: VecDeque<io::Result<String>>,
        terminated: bool,
    }

    impl FakeWorkerProcess {
        fn with_lines(lines: impl IntoIterator<Item = &'static str>) -> Self {
            Self {
                lines: lines.into_iter().map(|line| Ok(format!("{line}\n"))).collect(),
                terminated: false,
            }
        }
    }

    impl JsonlWorkerProcess for FakeWorkerProcess {
        fn read_jsonl_line(&mut self, buffer: &mut String) -> io::Result<usize> {
            let Some(line) = self.lines.pop_front() else {
                return Ok(0);
            };
            let line = line?;
            buffer.push_str(&line);
            Ok(line.len())
        }

        fn terminate(&mut self) -> io::Result<()> {
            self.terminated = true;
            Ok(())
        }
    }

    #[test]
    fn normalizes_a_successful_worker_stream_without_agent_content() {
        let mut process = FakeWorkerProcess::with_lines([
            r#"{"type":"thread.started","thread_id":"private"}"#,
            r#"{"type":"turn.started"}"#,
            r#"{"type":"item.completed","item":{"type":"agent_message","text":"sensitive"}}"#,
            r#"{"type":"turn.completed","usage":{"output_tokens":1}}"#,
        ]);

        let events = collect_normalized_events(&mut process).expect("stream should be normalized");

        assert!(matches!(events[0].kind(), ExecutionEventKind::Created));
        assert!(matches!(events[1].kind(), ExecutionEventKind::Running));
        assert!(
            matches!(events[2].kind(), ExecutionEventKind::Activity(activity) if activity.phase() == ExecutionActivityPhase::Completed && activity.kind() == "agent_message")
        );
        assert!(matches!(events[3].kind(), ExecutionEventKind::Completed));
    }

    #[test]
    fn normalizes_error_and_failure_events() {
        let mut process = FakeWorkerProcess::with_lines([
            r#"{"type":"error","message":"private transport details"}"#,
            r#"{"type":"turn.failed","error":{"message":"private"}}"#,
        ]);

        let events = collect_normalized_events(&mut process).expect("stream should be normalized");

        assert!(matches!(
            events[0].kind(),
            ExecutionEventKind::Diagnostic(ExecutionDiagnostic::RuntimeUnavailable)
        ));
        assert!(matches!(events[1].kind(), ExecutionEventKind::Failed));
    }

    #[test]
    fn cancellation_uses_the_process_port_without_starting_codex() {
        let mut process = FakeWorkerProcess::with_lines([]);

        cancel_worker(&mut process).expect("fake process should accept cancellation");

        assert!(process.terminated);
    }

    #[test]
    fn rejects_malformed_jsonl_without_exposing_the_payload() {
        let mut process = FakeWorkerProcess::with_lines(["not-json"]);

        let error = collect_normalized_events(&mut process).expect_err("malformed JSON must fail");

        assert_eq!(error, CodexJsonlError::MalformedEvent);
    }
}
