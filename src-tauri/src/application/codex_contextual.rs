use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    application::{ExecutionMetadataRepository, WorkspaceRepository, WorkspaceService},
    domain::{AgentRuntimeId, ExecutionId, ExecutionMetadata, ExecutionStatus, LocalId},
    events::{ExecutionEvent, ExecutionEventKind},
    infrastructure::{
        collect_normalized_events, CodexJsonlError, CodexWorkerProcessError,
        CodexWorkerProcessGateway, CodexWorkerRequest, ExecutionStoreError, SqliteExecutionStore,
    },
};

use super::{CodeEnvironmentService, CodeEnvironmentUseCaseError};

/// Runs the narrow, read-only Codex analysis job with native-owned context.
pub struct CodexContextualService {
    journal: SqliteExecutionStore,
}

#[derive(Debug, Clone)]
pub struct CodexAnalysisResult {
    pub execution_id: String,
    pub status: ExecutionStatus,
    pub activities: Vec<&'static str>,
}

impl CodexContextualService {
    #[must_use]
    pub fn new(journal: SqliteExecutionStore) -> Self {
        Self { journal }
    }

    pub fn analyze<R: WorkspaceRepository<Error = crate::infrastructure::WorkspaceStoreError>>(
        &self,
        initiative_id: &LocalId,
        workspace: &WorkspaceService<R>,
        environments: &CodeEnvironmentService,
    ) -> Result<CodexAnalysisResult, CodexContextualError> {
        let working_directory = environments
            .working_directory(initiative_id)
            .map_err(CodexContextualError::Environment)?;
        let prompt = build_analysis_prompt(initiative_id, workspace)?;
        let now = now();
        let metadata = ExecutionMetadata::started(
            ExecutionId::new(format!("codex-analysis-{now}"))
                .map_err(|_| CodexContextualError::Unavailable)?,
            AgentRuntimeId::Codex,
            now,
        );
        self.journal.save(&metadata).map_err(CodexContextualError::Journal)?;

        let gateway = CodexWorkerProcessGateway::new("codex", environments.worktree_root())
            .map_err(CodexContextualError::Worker)?;
        let request = CodexWorkerRequest::new(working_directory, prompt)
            .map_err(CodexContextualError::Worker)?;
        let mut process = match gateway.start_read_only(request) {
            Ok(process) => process,
            Err(error) => {
                self.save_terminal(&metadata, ExecutionStatus::Failed)?;
                return Err(CodexContextualError::Worker(error));
            }
        };
        let events = match collect_normalized_events(&mut process) {
            Ok(events) => events,
            Err(error) => {
                self.save_terminal(&metadata, ExecutionStatus::Failed)?;
                return Err(CodexContextualError::Stream(error));
            }
        };
        let status =
            if events.iter().any(|event| matches!(event.kind(), ExecutionEventKind::Completed)) {
                ExecutionStatus::Completed
            } else {
                ExecutionStatus::Failed
            };
        self.save_terminal(&metadata, status)?;
        let activities = events.iter().filter_map(activity_name).collect::<Vec<_>>();
        Ok(CodexAnalysisResult {
            execution_id: metadata.id().as_str().to_owned(),
            status,
            activities,
        })
    }

    fn save_terminal(
        &self,
        metadata: &ExecutionMetadata,
        status: ExecutionStatus,
    ) -> Result<(), CodexContextualError> {
        self.journal
            .save(&metadata.with_status(status, now()))
            .map_err(CodexContextualError::Journal)
    }
}

fn build_analysis_prompt<
    R: WorkspaceRepository<Error = crate::infrastructure::WorkspaceStoreError>,
>(
    initiative_id: &LocalId,
    workspace: &WorkspaceService<R>,
) -> Result<String, CodexContextualError> {
    let brief = workspace.get_brief(initiative_id).map_err(CodexContextualError::Workspace)?;
    let tasks = workspace.list_tasks(initiative_id).map_err(CodexContextualError::Workspace)?;
    let decisions =
        workspace.list_decisions(initiative_id).map_err(CodexContextualError::Workspace)?;
    let scope = brief.as_ref().map_or("Sem brief registrado.", |value| value.scope());
    let task_titles = tasks.iter().map(|value| value.title()).collect::<Vec<_>>().join("; ");
    let decision_summaries =
        decisions.iter().map(|value| value.summary()).collect::<Vec<_>>().join("; ");
    Ok(format!(
        "Analise esta worktree em modo somente leitura. Não altere arquivos, não execute comandos que escrevam e responda com riscos, testes recomendados e próximos passos. Contexto da iniciativa: escopo={scope}; tarefas={task_titles}; decisões={decision_summaries}."
    ))
}

fn activity_name(event: &ExecutionEvent) -> Option<&'static str> {
    match event.kind() {
        ExecutionEventKind::Activity(activity) => Some(match activity.kind() {
            "agent_message" => "agent_message",
            "reasoning" => "reasoning",
            "command_execution" => "command_execution",
            "file_change" => "file_change",
            "mcp_tool_call" => "mcp_tool_call",
            "web_search" => "web_search",
            "plan" => "plan",
            "error" => "error",
            _ => "other",
        }),
        _ => None,
    }
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |value| value.as_millis() as i64)
}

#[derive(Debug)]
pub enum CodexContextualError {
    Environment(CodeEnvironmentUseCaseError),
    Workspace(
        crate::application::WorkspaceUseCaseError<crate::infrastructure::WorkspaceStoreError>,
    ),
    Journal(ExecutionStoreError),
    Worker(CodexWorkerProcessError),
    Stream(CodexJsonlError),
    Unavailable,
}
