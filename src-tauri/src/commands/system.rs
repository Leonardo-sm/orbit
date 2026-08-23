use serde::Serialize;
use tauri::State;

use crate::{
    application::AppState,
    commands::contract::{CommandError, CommandResponse},
};

/// Reports the versioned availability of the Orbit core.
///
/// This is the reference path for future commands: transport DTOs are shaped
/// here, while the application service and domain own the actual behavior.
#[tauri::command]
pub fn get_system_status(
    state: State<'_, AppState>,
) -> Result<CommandResponse<SystemStatusDto>, CommandError> {
    system_status_response(&state)
}

fn system_status_response(
    state: &AppState,
) -> Result<CommandResponse<SystemStatusDto>, CommandError> {
    let status = state.system_status.get_status();

    if !status.is_ready() {
        return Err(CommandError::unavailable("The Orbit core is not ready."));
    }

    Ok(CommandResponse::success(SystemStatusDto {
        application_name: status.application_name().to_owned(),
        ready: status.is_ready(),
    }))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatusDto {
    application_name: String,
    ready: bool,
}

#[cfg(test)]
mod tests {
    use super::system_status_response;
    use crate::application::AppState;

    #[test]
    fn returns_a_versioned_transport_response() {
        let state = AppState::new();

        let response = system_status_response(&state).expect("status command should succeed");

        assert_eq!(response.data.application_name, "Orbit");
        assert!(response.data.ready);
        assert_eq!(response.meta.contract_version, "v1");
    }
}
