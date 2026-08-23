use crate::{domain::SystemStatus, infrastructure::RuntimeConfig};

/// Application use case for reporting the core's availability to a client.
pub struct SystemStatusService {
    config: RuntimeConfig,
}

impl SystemStatusService {
    #[must_use]
    pub fn new(config: RuntimeConfig) -> Self {
        Self { config }
    }

    #[must_use]
    pub fn get_status(&self) -> SystemStatus {
        SystemStatus::ready(self.config.app_name())
    }
}

#[cfg(test)]
mod tests {
    use super::SystemStatusService;
    use crate::infrastructure::RuntimeConfig;

    #[test]
    fn reports_the_ready_domain_status() {
        let service = SystemStatusService::new(RuntimeConfig::for_tests("Orbit Test"));

        let status = service.get_status();

        assert_eq!(status.application_name(), "Orbit Test");
        assert!(status.is_ready());
    }
}
