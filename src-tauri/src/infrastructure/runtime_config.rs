/// Configuration loaded during application boot.
///
/// The current values are deliberately non-sensitive. Future user settings and
/// credentials will be loaded through dedicated infrastructure adapters rather
/// than environment access from command handlers.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    app_name: String,
}

impl RuntimeConfig {
    #[must_use]
    pub fn load() -> Self {
        Self { app_name: "Orbit".to_owned() }
    }

    #[cfg(test)]
    #[must_use]
    pub fn for_tests(app_name: impl Into<String>) -> Self {
        Self { app_name: app_name.into() }
    }

    #[must_use]
    pub fn app_name(&self) -> &str {
        &self.app_name
    }
}
