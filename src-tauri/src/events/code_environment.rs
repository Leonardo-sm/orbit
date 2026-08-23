use serde::Serialize;

pub const CODE_ENVIRONMENT_CHANGED_EVENT: &str = "orbit://code-environment-changed";
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeEnvironmentChangedEvent {
    pub initiative_id: String,
    pub action: &'static str,
}
