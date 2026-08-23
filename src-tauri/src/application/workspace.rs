use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::domain::{
    Artifact, Brief, Decision, Initiative, InitiativeStatus, LocalId, Project, ProjectStatus, Task,
    TaskPriority, TaskStatus, TimelineActor, TimelineEntry, WorkspaceDomainError,
};

/// Persistence port for the local-first workspace aggregate.
pub trait WorkspaceRepository {
    type Error;

    fn save_project(&self, project: &Project) -> Result<(), Self::Error>;
    fn get_project(&self, id: &LocalId) -> Result<Option<Project>, Self::Error>;
    fn list_projects(&self, status: ProjectStatus) -> Result<Vec<Project>, Self::Error>;
    fn save_initiative(&self, initiative: &Initiative) -> Result<(), Self::Error>;
    fn get_initiative(&self, id: &LocalId) -> Result<Option<Initiative>, Self::Error>;
    fn list_initiatives(&self, project_id: &LocalId) -> Result<Vec<Initiative>, Self::Error>;
    fn save_task(&self, task: &Task) -> Result<(), Self::Error>;
    fn get_task(&self, id: &LocalId) -> Result<Option<Task>, Self::Error>;
    fn list_tasks(&self, initiative_id: &LocalId) -> Result<Vec<Task>, Self::Error>;
    fn save_timeline_entry(&self, entry: &TimelineEntry) -> Result<(), Self::Error>;
    fn save_brief(&self, brief: &Brief) -> Result<(), Self::Error>;
    fn get_brief(&self, initiative_id: &LocalId) -> Result<Option<Brief>, Self::Error>;
    fn save_decision(&self, decision: &Decision) -> Result<(), Self::Error>;
    fn list_decisions(&self, initiative_id: &LocalId) -> Result<Vec<Decision>, Self::Error>;
    fn save_artifact(&self, artifact: &Artifact) -> Result<(), Self::Error>;
    fn list_artifacts(&self, initiative_id: &LocalId) -> Result<Vec<Artifact>, Self::Error>;
    fn search(
        &self,
        query: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<WorkspaceSearchItem>, Self::Error>;
    fn export_backup(&self, target: &Path) -> Result<(), Self::Error>;
    fn list_timeline(
        &self,
        initiative_id: &LocalId,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<TimelineEntry>, Self::Error>;
}

/// Domain-facing use cases for the local workspace. All timestamps and IDs originate in Rust.
pub struct WorkspaceService<R>
where
    R: WorkspaceRepository,
{
    repository: R,
}

impl<R> WorkspaceService<R>
where
    R: WorkspaceRepository,
{
    #[must_use]
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn create_project(
        &self,
        name: impl Into<String>,
    ) -> Result<Project, WorkspaceUseCaseError<R::Error>> {
        let now = now_epoch_millis();
        let project = Project::create(LocalId::generate("project"), name, now)
            .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_project(&project).map_err(WorkspaceUseCaseError::Repository)?;
        Ok(project)
    }

    pub fn archive_project(
        &self,
        id: &LocalId,
    ) -> Result<Project, WorkspaceUseCaseError<R::Error>> {
        let project = self.require_project(id)?;
        let archived = project.archive(now_epoch_millis());
        self.repository.save_project(&archived).map_err(WorkspaceUseCaseError::Repository)?;
        Ok(archived)
    }

    pub fn list_active_projects(&self) -> Result<Vec<Project>, WorkspaceUseCaseError<R::Error>> {
        self.repository
            .list_projects(ProjectStatus::Active)
            .map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn create_initiative(
        &self,
        project_id: &LocalId,
        title: impl Into<String>,
        objective: impl Into<String>,
    ) -> Result<Initiative, WorkspaceUseCaseError<R::Error>> {
        let project = self.require_project(project_id)?;
        if project.status() == ProjectStatus::Archived {
            return Err(WorkspaceUseCaseError::ProjectArchived);
        }

        let now = now_epoch_millis();
        let initiative = Initiative::create(
            LocalId::generate("initiative"),
            project_id.clone(),
            title,
            objective,
            now,
        )
        .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_initiative(&initiative).map_err(WorkspaceUseCaseError::Repository)?;
        self.record_timeline(&initiative, TimelineActor::Human, "initiative_created", now)?;
        Ok(initiative)
    }

    pub fn transition_initiative(
        &self,
        id: &LocalId,
        status: InitiativeStatus,
    ) -> Result<Initiative, WorkspaceUseCaseError<R::Error>> {
        let initiative = self.require_initiative(id)?;
        let now = now_epoch_millis();
        let updated =
            initiative.transition_to(status, now).map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_initiative(&updated).map_err(WorkspaceUseCaseError::Repository)?;
        self.record_timeline(&updated, TimelineActor::Human, "initiative_status_changed", now)?;
        Ok(updated)
    }

    pub fn list_initiatives(
        &self,
        project_id: &LocalId,
    ) -> Result<Vec<Initiative>, WorkspaceUseCaseError<R::Error>> {
        self.repository.list_initiatives(project_id).map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn initiative(
        &self,
        id: &LocalId,
    ) -> Result<Option<Initiative>, WorkspaceUseCaseError<R::Error>> {
        self.repository.get_initiative(id).map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn create_task(
        &self,
        initiative_id: &LocalId,
        title: impl Into<String>,
        priority: TaskPriority,
    ) -> Result<Task, WorkspaceUseCaseError<R::Error>> {
        let initiative = self.require_initiative(initiative_id)?;
        if matches!(initiative.status(), InitiativeStatus::Delivered | InitiativeStatus::Archived) {
            return Err(WorkspaceUseCaseError::InitiativeClosed);
        }
        let now = now_epoch_millis();
        let task =
            Task::create(LocalId::generate("task"), initiative_id.clone(), title, priority, now)
                .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_task(&task).map_err(WorkspaceUseCaseError::Repository)?;
        self.record_timeline(&initiative, TimelineActor::Human, "task_created", now)?;
        Ok(task)
    }

    pub fn list_tasks(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Vec<Task>, WorkspaceUseCaseError<R::Error>> {
        self.repository.list_tasks(initiative_id).map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn transition_task(
        &self,
        id: &LocalId,
        status: TaskStatus,
    ) -> Result<Task, WorkspaceUseCaseError<R::Error>> {
        let task = self
            .repository
            .get_task(id)
            .map_err(WorkspaceUseCaseError::Repository)?
            .ok_or(WorkspaceUseCaseError::TaskNotFound)?;
        let updated = task
            .transition_to(status, now_epoch_millis())
            .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_task(&updated).map_err(WorkspaceUseCaseError::Repository)?;
        Ok(updated)
    }

    pub fn list_timeline(
        &self,
        initiative_id: &LocalId,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<TimelineEntry>, WorkspaceUseCaseError<R::Error>> {
        let limit = limit.clamp(1, 100);
        self.repository
            .list_timeline(initiative_id, offset, limit)
            .map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn save_brief(&self, brief: Brief) -> Result<Brief, WorkspaceUseCaseError<R::Error>> {
        let initiative = self.require_initiative(brief.initiative_id())?;
        self.repository.save_brief(&brief).map_err(WorkspaceUseCaseError::Repository)?;
        self.record_timeline(
            &initiative,
            TimelineActor::Human,
            "brief_updated",
            brief.updated_at_epoch_millis(),
        )?;
        Ok(brief)
    }

    pub fn get_brief(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Option<Brief>, WorkspaceUseCaseError<R::Error>> {
        self.repository.get_brief(initiative_id).map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn record_decision(
        &self,
        initiative_id: &LocalId,
        summary: impl Into<String>,
        rationale: impl Into<String>,
    ) -> Result<Decision, WorkspaceUseCaseError<R::Error>> {
        let initiative = self.require_initiative(initiative_id)?;
        let now = now_epoch_millis();
        let decision = Decision::record(
            LocalId::generate("decision"),
            initiative_id.clone(),
            summary,
            rationale,
            now,
        )
        .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_decision(&decision).map_err(WorkspaceUseCaseError::Repository)?;
        self.record_timeline(&initiative, TimelineActor::Human, "decision_recorded", now)?;
        Ok(decision)
    }

    pub fn list_decisions(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Vec<Decision>, WorkspaceUseCaseError<R::Error>> {
        self.repository.list_decisions(initiative_id).map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn record_artifact(
        &self,
        initiative_id: &LocalId,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> Result<Artifact, WorkspaceUseCaseError<R::Error>> {
        let initiative = self.require_initiative(initiative_id)?;
        let now = now_epoch_millis();
        let artifact = Artifact::record(
            LocalId::generate("artifact"),
            initiative_id.clone(),
            title,
            content,
            now,
        )
        .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_artifact(&artifact).map_err(WorkspaceUseCaseError::Repository)?;
        self.record_timeline(&initiative, TimelineActor::Human, "artifact_recorded", now)?;
        Ok(artifact)
    }

    pub fn list_artifacts(
        &self,
        initiative_id: &LocalId,
    ) -> Result<Vec<Artifact>, WorkspaceUseCaseError<R::Error>> {
        self.repository.list_artifacts(initiative_id).map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn search(
        &self,
        query: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<WorkspaceSearchItem>, WorkspaceUseCaseError<R::Error>> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        self.repository
            .search(query, offset, limit.clamp(1, 50))
            .map_err(WorkspaceUseCaseError::Repository)
    }

    pub fn export_backup(&self, target: &Path) -> Result<(), WorkspaceUseCaseError<R::Error>> {
        self.repository.export_backup(target).map_err(WorkspaceUseCaseError::Repository)
    }

    fn require_project(&self, id: &LocalId) -> Result<Project, WorkspaceUseCaseError<R::Error>> {
        self.repository
            .get_project(id)
            .map_err(WorkspaceUseCaseError::Repository)?
            .ok_or(WorkspaceUseCaseError::ProjectNotFound)
    }

    fn require_initiative(
        &self,
        id: &LocalId,
    ) -> Result<Initiative, WorkspaceUseCaseError<R::Error>> {
        self.repository
            .get_initiative(id)
            .map_err(WorkspaceUseCaseError::Repository)?
            .ok_or(WorkspaceUseCaseError::InitiativeNotFound)
    }

    fn record_timeline(
        &self,
        initiative: &Initiative,
        actor: TimelineActor,
        action: &str,
        now: i64,
    ) -> Result<(), WorkspaceUseCaseError<R::Error>> {
        let entry = TimelineEntry::record(
            LocalId::generate("timeline"),
            initiative.id().clone(),
            actor,
            action,
            now,
        )
        .map_err(WorkspaceUseCaseError::Domain)?;
        self.repository.save_timeline_entry(&entry).map_err(WorkspaceUseCaseError::Repository)
    }
}

fn now_epoch_millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |duration| duration.as_millis() as i64)
}

#[derive(Debug, PartialEq, Eq)]
pub enum WorkspaceUseCaseError<E> {
    Domain(WorkspaceDomainError),
    Repository(E),
    ProjectNotFound,
    ProjectArchived,
    InitiativeNotFound,
    InitiativeClosed,
    TaskNotFound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSearchItem {
    pub id: String,
    pub kind: WorkspaceSearchKind,
    pub title: String,
    pub detail: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceSearchKind {
    Project,
    Initiative,
    Task,
    Decision,
    Artifact,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::HashMap};

    #[derive(Default)]
    struct FakeRepository {
        projects: RefCell<HashMap<String, Project>>,
        initiatives: RefCell<HashMap<String, Initiative>>,
        tasks: RefCell<HashMap<String, Task>>,
        timeline: RefCell<Vec<TimelineEntry>>,
    }
    impl WorkspaceRepository for FakeRepository {
        type Error = ();
        fn save_project(&self, value: &Project) -> Result<(), Self::Error> {
            self.projects.borrow_mut().insert(value.id().as_str().to_owned(), value.clone());
            Ok(())
        }
        fn get_project(&self, id: &LocalId) -> Result<Option<Project>, Self::Error> {
            Ok(self.projects.borrow().get(id.as_str()).cloned())
        }
        fn list_projects(&self, status: ProjectStatus) -> Result<Vec<Project>, Self::Error> {
            Ok(self
                .projects
                .borrow()
                .values()
                .filter(|value| value.status() == status)
                .cloned()
                .collect())
        }
        fn save_initiative(&self, value: &Initiative) -> Result<(), Self::Error> {
            self.initiatives.borrow_mut().insert(value.id().as_str().to_owned(), value.clone());
            Ok(())
        }
        fn get_initiative(&self, id: &LocalId) -> Result<Option<Initiative>, Self::Error> {
            Ok(self.initiatives.borrow().get(id.as_str()).cloned())
        }
        fn list_initiatives(&self, project_id: &LocalId) -> Result<Vec<Initiative>, Self::Error> {
            Ok(self
                .initiatives
                .borrow()
                .values()
                .filter(|value| value.project_id() == project_id)
                .cloned()
                .collect())
        }
        fn save_task(&self, value: &Task) -> Result<(), Self::Error> {
            self.tasks.borrow_mut().insert(value.id().as_str().to_owned(), value.clone());
            Ok(())
        }
        fn get_task(&self, id: &LocalId) -> Result<Option<Task>, Self::Error> {
            Ok(self.tasks.borrow().get(id.as_str()).cloned())
        }
        fn list_tasks(&self, initiative_id: &LocalId) -> Result<Vec<Task>, Self::Error> {
            Ok(self
                .tasks
                .borrow()
                .values()
                .filter(|value| value.initiative_id() == initiative_id)
                .cloned()
                .collect())
        }
        fn save_timeline_entry(&self, value: &TimelineEntry) -> Result<(), Self::Error> {
            self.timeline.borrow_mut().push(value.clone());
            Ok(())
        }
        fn save_brief(&self, _value: &Brief) -> Result<(), Self::Error> {
            Ok(())
        }
        fn get_brief(&self, _initiative_id: &LocalId) -> Result<Option<Brief>, Self::Error> {
            Ok(None)
        }
        fn save_decision(&self, _value: &Decision) -> Result<(), Self::Error> {
            Ok(())
        }
        fn list_decisions(&self, _initiative_id: &LocalId) -> Result<Vec<Decision>, Self::Error> {
            Ok(Vec::new())
        }
        fn save_artifact(&self, _value: &Artifact) -> Result<(), Self::Error> {
            Ok(())
        }
        fn list_artifacts(&self, _initiative_id: &LocalId) -> Result<Vec<Artifact>, Self::Error> {
            Ok(Vec::new())
        }
        fn search(
            &self,
            _query: &str,
            _offset: u32,
            _limit: u32,
        ) -> Result<Vec<WorkspaceSearchItem>, Self::Error> {
            Ok(Vec::new())
        }
        fn export_backup(&self, _target: &Path) -> Result<(), Self::Error> {
            Ok(())
        }
        fn list_timeline(
            &self,
            initiative_id: &LocalId,
            offset: u32,
            limit: u32,
        ) -> Result<Vec<TimelineEntry>, Self::Error> {
            Ok(self
                .timeline
                .borrow()
                .iter()
                .filter(|value| value.initiative_id() == initiative_id)
                .skip(offset as usize)
                .take(limit as usize)
                .cloned()
                .collect())
        }
    }

    #[test]
    fn creates_a_local_initiative_and_audits_it() {
        let service = WorkspaceService::new(FakeRepository::default());
        let project = service.create_project("Orbit").unwrap();
        let initiative =
            service.create_initiative(project.id(), "Local workspace", "Persist work").unwrap();
        assert_eq!(service.list_timeline(initiative.id(), 0, 20).unwrap().len(), 1);
    }

    #[test]
    fn refuses_tasks_for_a_delivered_initiative() {
        let service = WorkspaceService::new(FakeRepository::default());
        let project = service.create_project("Orbit").unwrap();
        let initiative =
            service.create_initiative(project.id(), "Local workspace", "Persist work").unwrap();
        let planned =
            service.transition_initiative(initiative.id(), InitiativeStatus::Planned).unwrap();
        let in_progress =
            service.transition_initiative(planned.id(), InitiativeStatus::InProgress).unwrap();
        let in_review =
            service.transition_initiative(in_progress.id(), InitiativeStatus::InReview).unwrap();
        let delivered =
            service.transition_initiative(in_review.id(), InitiativeStatus::Delivered).unwrap();
        assert_eq!(
            service.create_task(delivered.id(), "Too late", TaskPriority::Normal),
            Err(WorkspaceUseCaseError::InitiativeClosed)
        );
    }
}
