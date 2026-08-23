use serde::Serialize;
use tauri::State;

use crate::{
    application::{AgentRuntime, AppState, CodexInteractiveService},
    commands::contract::{CommandError, CommandResponse},
    domain::{
        AgentRuntimeId, RuntimeAction, RuntimeAvailability, RuntimeCapability, RuntimeStatus,
    },
};

/// Performs only the native App Server handshake. No provider thread or turn
/// is created, and protocol details never cross into the WebView.
#[tauri::command]
pub fn probe_codex_app_server() -> Result<CommandResponse<AppServerProbeDto>, CommandError> {
    CodexInteractiveService::with_default_runtime()
        .verify_app_server()
        .map_err(|error| CommandError::unavailable(error.to_string()))?;

    Ok(CommandResponse::success(AppServerProbeDto { ready: true }))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppServerProbeDto {
    ready: bool,
}

/// Returns a safe diagnostic for the Codex runtime configured by the core.
#[tauri::command]
pub fn get_runtime_diagnostics(
    state: State<'_, AppState>,
) -> CommandResponse<RuntimeDiagnosticDto> {
    runtime_diagnostics_response(&state.runtime_diagnostics)
}

fn runtime_diagnostics_response(
    runtime: &dyn AgentRuntime,
) -> CommandResponse<RuntimeDiagnosticDto> {
    let availability = runtime.detect();

    CommandResponse::success(RuntimeDiagnosticDto::from(availability))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDiagnosticDto {
    runtime: &'static str,
    status: &'static str,
    version: Option<String>,
    message: String,
    capabilities: Vec<RuntimeCapabilityDto>,
    allowed_actions: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeCapabilityDto {
    capability: &'static str,
    status: &'static str,
}

impl From<RuntimeAvailability> for RuntimeDiagnosticDto {
    fn from(value: RuntimeAvailability) -> Self {
        Self {
            runtime: runtime_name(value.runtime()),
            status: status_name(value.status()),
            version: value.version().map(ToOwned::to_owned),
            message: value.message().to_owned(),
            capabilities: [
                RuntimeCapability::InteractiveSession,
                RuntimeCapability::Worker,
                RuntimeCapability::Approval,
                RuntimeCapability::Resume,
            ]
            .into_iter()
            .map(|capability| RuntimeCapabilityDto {
                capability: capability_name(capability),
                status: if value.capabilities().is_available(capability) {
                    "available"
                } else {
                    "unavailable"
                },
            })
            .collect(),
            allowed_actions: value.allowed_actions().into_iter().map(action_name).collect(),
        }
    }
}

const fn runtime_name(runtime: AgentRuntimeId) -> &'static str {
    match runtime {
        AgentRuntimeId::Codex => "codex",
    }
}

const fn status_name(status: RuntimeStatus) -> &'static str {
    match status {
        RuntimeStatus::Available => "available",
        RuntimeStatus::Degraded => "degraded",
        RuntimeStatus::Unavailable => "unavailable",
    }
}

const fn capability_name(capability: RuntimeCapability) -> &'static str {
    match capability {
        RuntimeCapability::InteractiveSession => "interactive_session",
        RuntimeCapability::Worker => "worker",
        RuntimeCapability::Approval => "approval",
        RuntimeCapability::Resume => "resume",
    }
}

const fn action_name(action: RuntimeAction) -> &'static str {
    match action {
        RuntimeAction::RetryDiagnostics => "retry_diagnostics",
        RuntimeAction::StartNewExecution => "start_new_execution",
    }
}

#[cfg(test)]
mod tests {
    use super::runtime_diagnostics_response;
    use crate::{
        application::AgentRuntime,
        domain::{AgentRuntimeId, RuntimeAvailability},
    };

    struct MissingRuntime;

    impl AgentRuntime for MissingRuntime {
        fn detect(&self) -> RuntimeAvailability {
            RuntimeAvailability::unavailable(AgentRuntimeId::Codex, "Codex CLI não encontrado.")
        }
    }

    #[test]
    fn serializes_an_unavailable_runtime_without_process_details() {
        let response = runtime_diagnostics_response(&MissingRuntime);

        assert_eq!(response.data.runtime, "codex");
        assert_eq!(response.data.status, "unavailable");
        assert_eq!(response.data.version, None);
        assert_eq!(response.data.message, "Codex CLI não encontrado.");
        assert_eq!(response.data.capabilities.len(), 4);
        assert_eq!(response.data.allowed_actions, vec!["retry_diagnostics"]);
        assert_eq!(response.meta.contract_version, "v1");
    }

    struct DegradedRuntime;

    impl AgentRuntime for DegradedRuntime {
        fn detect(&self) -> RuntimeAvailability {
            RuntimeAvailability::degraded(
                AgentRuntimeId::Codex,
                "codex-cli 0.141.0",
                crate::domain::RuntimeCapabilities::detected(true, true),
                "Capacidades limitadas.",
            )
        }
    }

    #[test]
    fn serializes_only_safe_capabilities_for_a_degraded_runtime() {
        let response = runtime_diagnostics_response(&DegradedRuntime);

        assert_eq!(response.data.status, "degraded");
        assert_eq!(response.data.capabilities[0].capability, "interactive_session");
        assert_eq!(response.data.capabilities[0].status, "available");
        assert_eq!(response.data.capabilities[2].capability, "approval");
        assert_eq!(response.data.capabilities[2].status, "unavailable");
        assert_eq!(response.data.allowed_actions, vec!["retry_diagnostics", "start_new_execution"]);
    }
}
