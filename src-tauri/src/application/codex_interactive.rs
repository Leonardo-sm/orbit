use crate::{
    application::InteractiveAgentSession,
    infrastructure::{CodexAppServerError, CodexAppServerGateway},
};

/// Minimal native use case that verifies the App Server handshake.
///
/// It deliberately does not create a provider thread or send a turn. A later
/// use case will own the long-lived session together with its Orbit journal.
pub struct CodexInteractiveService {
    gateway: CodexAppServerGateway,
}

impl CodexInteractiveService {
    #[must_use]
    pub fn with_default_runtime() -> Self {
        Self { gateway: CodexAppServerGateway::new("codex") }
    }

    pub fn verify_app_server(&self) -> Result<(), CodexAppServerError> {
        let mut session = self.gateway.start()?;
        session.initialize()?;
        session.close()
    }
}
