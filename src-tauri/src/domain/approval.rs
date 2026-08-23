use super::CodexSessionId;

/// Core-owned identifier for a single approval callback.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApprovalId(String);

impl ApprovalId {
    pub fn new(value: impl Into<String>) -> Result<Self, ApprovalDomainError> {
        let value = value.into();
        if value.trim().is_empty() || value.len() > 128 {
            return Err(ApprovalDomainError::InvalidId);
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An intentionally small classification suitable for the WebView.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalEffect {
    CommandExecution,
    FileChange,
    PermissionChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    Approve,
    Reject,
}

/// A safe approval preview: no command, patch, path, token, or provider ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    id: ApprovalId,
    session_id: CodexSessionId,
    effect: ApprovalEffect,
    expires_at_epoch_millis: i64,
}

impl ApprovalRequest {
    #[must_use]
    pub const fn new(
        id: ApprovalId,
        session_id: CodexSessionId,
        effect: ApprovalEffect,
        expires_at_epoch_millis: i64,
    ) -> Self {
        Self { id, session_id, effect, expires_at_epoch_millis }
    }

    pub fn decide(
        &self,
        session_id: &CodexSessionId,
        now: i64,
        decision: ApprovalDecision,
    ) -> Result<ApprovalResolution, ApprovalDomainError> {
        if self.session_id != *session_id {
            return Err(ApprovalDomainError::SessionMismatch);
        }
        if now > self.expires_at_epoch_millis {
            return Err(ApprovalDomainError::Expired);
        }
        Ok(ApprovalResolution { id: self.id.clone(), decision })
    }

    #[must_use]
    pub const fn id(&self) -> &ApprovalId {
        &self.id
    }
    #[must_use]
    pub const fn effect(&self) -> ApprovalEffect {
        self.effect
    }
    #[must_use]
    pub const fn expires_at_epoch_millis(&self) -> i64 {
        self.expires_at_epoch_millis
    }
}

/// A backend-validated decision that a provider adapter may apply later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalResolution {
    id: ApprovalId,
    decision: ApprovalDecision,
}
impl ApprovalResolution {
    #[must_use]
    pub const fn id(&self) -> &ApprovalId {
        &self.id
    }
    #[must_use]
    pub const fn decision(&self) -> ApprovalDecision {
        self.decision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDomainError {
    Expired,
    InvalidId,
    SessionMismatch,
}
impl std::fmt::Display for ApprovalDomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("A aprovação solicitada não é mais válida.")
    }
}
impl std::error::Error for ApprovalDomainError {}

#[cfg(test)]
mod tests {
    use super::{
        ApprovalDecision, ApprovalDomainError, ApprovalEffect, ApprovalId, ApprovalRequest,
    };
    use crate::domain::CodexSessionId;

    #[test]
    fn rejects_expired_or_cross_session_decisions() {
        let request = ApprovalRequest::new(
            ApprovalId::new("approval-1").expect("id"),
            CodexSessionId::new("session-1").expect("id"),
            ApprovalEffect::CommandExecution,
            20,
        );
        assert!(matches!(
            request.decide(
                &CodexSessionId::new("session-2").expect("id"),
                10,
                ApprovalDecision::Approve
            ),
            Err(ApprovalDomainError::SessionMismatch)
        ));
        assert!(matches!(
            request.decide(
                &CodexSessionId::new("session-1").expect("id"),
                21,
                ApprovalDecision::Approve
            ),
            Err(ApprovalDomainError::Expired)
        ));
    }
}
