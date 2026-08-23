use serde::Serialize;

/// Contract version currently exposed by Tauri commands.
pub const CONTRACT_VERSION: &str = "v1";

/// Success envelope shared by all command responses.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResponse<T> {
    pub data: T,
    pub meta: ResponseMetadata,
}

impl<T> CommandResponse<T> {
    #[must_use]
    pub fn success(data: T) -> Self {
        Self { data, meta: ResponseMetadata { contract_version: CONTRACT_VERSION } }
    }
}

/// Metadata that lets clients evolve their DTO handling deliberately.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseMetadata {
    pub contract_version: &'static str,
}

/// Errors safe to return across the WebView boundary.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
}

impl CommandError {
    #[must_use]
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self { code: ErrorCode::Unavailable, message: message.into(), retryable: true }
    }

    #[must_use]
    pub fn validation(message: impl Into<String>) -> Self {
        Self { code: ErrorCode::Validation, message: message.into(), retryable: false }
    }

    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self { code: ErrorCode::NotFound, message: message.into(), retryable: false }
    }

    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self { code: ErrorCode::Conflict, message: message.into(), retryable: false }
    }
}

/// Stable, machine-readable error categories for UI behavior.
#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Unavailable,
    Validation,
    NotFound,
    Conflict,
}
