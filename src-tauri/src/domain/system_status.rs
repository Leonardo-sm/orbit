/// Stable domain representation of the core's availability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemStatus {
    application_name: String,
    ready: bool,
}

impl SystemStatus {
    #[must_use]
    pub fn ready(application_name: impl Into<String>) -> Self {
        Self { application_name: application_name.into(), ready: true }
    }

    #[must_use]
    pub fn application_name(&self) -> &str {
        &self.application_name
    }

    #[must_use]
    pub const fn is_ready(&self) -> bool {
        self.ready
    }
}
