use crate::domain::{ExecutionMetadata, ExecutionStatus};

/// Port for the non-sensitive execution journal owned by the native core.
pub trait ExecutionMetadataRepository {
    type Error;

    fn save(&self, execution: &ExecutionMetadata) -> Result<(), Self::Error>;
    fn list_with_status(
        &self,
        status: ExecutionStatus,
    ) -> Result<Vec<ExecutionMetadata>, Self::Error>;
}

/// Applies recovery rules after Orbit starts again.
pub struct ExecutionRecoveryService<R>
where
    R: ExecutionMetadataRepository,
{
    repository: R,
}

impl<R> ExecutionRecoveryService<R>
where
    R: ExecutionMetadataRepository,
{
    #[must_use]
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn register_started(&self, execution: &ExecutionMetadata) -> Result<(), R::Error> {
        self.repository.save(execution)
    }

    /// Persists a terminal result reported by a runtime without retaining its raw output.
    pub fn register_failed(
        &self,
        execution: &ExecutionMetadata,
        failed_at_epoch_millis: i64,
    ) -> Result<(), R::Error> {
        let failed = execution.with_status(ExecutionStatus::Failed, failed_at_epoch_millis);
        self.repository.save(&failed)
    }

    pub fn recover_after_restart(
        &self,
        recovered_at_epoch_millis: i64,
    ) -> Result<Vec<ExecutionMetadata>, R::Error> {
        let running = self.repository.list_with_status(ExecutionStatus::Running)?;
        let recovered = running
            .iter()
            .map(|execution| execution.recover_after_restart(recovered_at_epoch_millis))
            .collect::<Vec<_>>();

        for execution in &recovered {
            self.repository.save(execution)?;
        }

        Ok(recovered)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::HashMap};

    use super::{ExecutionMetadataRepository, ExecutionRecoveryService};
    use crate::domain::{AgentRuntimeId, ExecutionId, ExecutionMetadata, ExecutionStatus};

    #[derive(Default)]
    struct FakeRepository {
        executions: RefCell<HashMap<String, ExecutionMetadata>>,
    }

    impl ExecutionMetadataRepository for FakeRepository {
        type Error = ();

        fn save(&self, execution: &ExecutionMetadata) -> Result<(), Self::Error> {
            self.executions
                .borrow_mut()
                .insert(execution.id().as_str().to_owned(), execution.clone());
            Ok(())
        }

        fn list_with_status(
            &self,
            status: ExecutionStatus,
        ) -> Result<Vec<ExecutionMetadata>, Self::Error> {
            Ok(self
                .executions
                .borrow()
                .values()
                .filter(|execution| execution.status() == status)
                .cloned()
                .collect())
        }
    }

    #[test]
    fn recovers_only_executions_that_were_running() {
        let repository = FakeRepository::default();
        let service = ExecutionRecoveryService::new(repository);
        let running = ExecutionMetadata::started(
            ExecutionId::new("running").expect("id should be valid"),
            AgentRuntimeId::Codex,
            10,
        );
        let completed = ExecutionMetadata::started(
            ExecutionId::new("completed").expect("id should be valid"),
            AgentRuntimeId::Codex,
            10,
        )
        .with_status(ExecutionStatus::Completed, 20);

        service.register_started(&running).expect("running execution should be stored");
        service.register_started(&completed).expect("completed execution should be stored");

        let recovered = service.recover_after_restart(30).expect("recovery should succeed");

        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].status(), ExecutionStatus::RecoveryRequired);
    }

    #[test]
    fn records_runtime_failures_as_terminal_journal_entries() {
        let repository = FakeRepository::default();
        let service = ExecutionRecoveryService::new(repository);
        let running = ExecutionMetadata::started(
            ExecutionId::new("failed-worker").expect("id should be valid"),
            AgentRuntimeId::Codex,
            10,
        );

        service.register_started(&running).expect("execution should be stored");
        service.register_failed(&running, 20).expect("failure should be stored");

        let recovered = service.recover_after_restart(30).expect("recovery should succeed");

        assert!(recovered.is_empty());
    }
}
