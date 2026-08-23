use crate::domain::RuntimeAvailability;

/// Port implemented by each agent runtime adapter.
///
/// It exposes product-level operations only; it is never a generic shell API.
pub trait AgentRuntime: Send + Sync {
    fn detect(&self) -> RuntimeAvailability;
}

/// Application service used by commands to obtain runtime diagnostics.
pub struct RuntimeDiagnosticsService<T>
where
    T: AgentRuntime,
{
    runtime: T,
}

impl<T> RuntimeDiagnosticsService<T>
where
    T: AgentRuntime,
{
    #[must_use]
    pub fn new(runtime: T) -> Self {
        Self { runtime }
    }
}

impl<T> AgentRuntime for RuntimeDiagnosticsService<T>
where
    T: AgentRuntime,
{
    fn detect(&self) -> RuntimeAvailability {
        self.runtime.detect()
    }
}

#[cfg(test)]
mod tests {
    use super::{AgentRuntime, RuntimeDiagnosticsService};
    use crate::domain::{AgentRuntimeId, RuntimeAvailability, RuntimeStatus};

    struct FakeRuntime;

    impl AgentRuntime for FakeRuntime {
        fn detect(&self) -> RuntimeAvailability {
            RuntimeAvailability::available(AgentRuntimeId::Codex, "codex-cli 0.141.0")
        }
    }

    #[test]
    fn delegates_detection_to_the_runtime_adapter() {
        let diagnostics = RuntimeDiagnosticsService::new(FakeRuntime);

        let availability = diagnostics.detect();

        assert_eq!(availability.status(), RuntimeStatus::Available);
        assert_eq!(availability.version(), Some("codex-cli 0.141.0"));
    }
}
