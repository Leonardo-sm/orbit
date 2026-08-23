use crate::domain::ApprovalEffect;

/// Safe, stable lifecycle events delivered to the WebView.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexSessionEvent {
    pub session_id: String,
    pub kind: CodexSessionEventKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexSessionEventKind {
    Started,
    Activity,
    Changed,
    AwaitingApproval(ApprovalEffect),
    Completed,
    Failed,
    Interrupted,
}

/// Converts known provider method names into Orbit categories while dropping
/// every payload and unknown notification.
pub fn normalize_codex_notification(method: &str) -> Option<CodexSessionEventKind> {
    match method {
        "turn/started" => Some(CodexSessionEventKind::Started),
        "item/started" | "item/completed" => Some(CodexSessionEventKind::Activity),
        "thread/updated" => Some(CodexSessionEventKind::Changed),
        "turn/completed" => Some(CodexSessionEventKind::Completed),
        "turn/failed" => Some(CodexSessionEventKind::Failed),
        "turn/interrupted" => Some(CodexSessionEventKind::Interrupted),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{normalize_codex_notification, CodexSessionEventKind};
    #[test]
    fn normalizes_only_known_provider_notifications() {
        assert_eq!(
            normalize_codex_notification("turn/started"),
            Some(CodexSessionEventKind::Started)
        );
        assert_eq!(normalize_codex_notification("provider/private/log"), None);
    }
}
