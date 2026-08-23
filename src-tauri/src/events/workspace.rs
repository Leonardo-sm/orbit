use serde::Serialize;

/// Stable event emitted after a local workspace mutation has been persisted.
pub const WORKSPACE_CHANGED_EVENT: &str = "orbit://workspace-changed";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceEntityKind {
    Project,
    Initiative,
    Task,
    Brief,
    Decision,
    Artifact,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceChangedEvent {
    pub entity: WorkspaceEntityKind,
    pub id: String,
    pub initiative_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{WorkspaceChangedEvent, WorkspaceEntityKind};

    #[test]
    fn serializes_a_minimal_stable_change_contract() {
        let event = WorkspaceChangedEvent {
            entity: WorkspaceEntityKind::Task,
            id: "task-1".to_owned(),
            initiative_id: Some("initiative-1".to_owned()),
        };

        let payload = serde_json::to_value(event).expect("event must serialize");

        assert_eq!(payload["entity"], "task");
        assert_eq!(payload["id"], "task-1");
        assert_eq!(payload["initiativeId"], "initiative-1");
        assert!(payload.get("content").is_none());
    }
}
