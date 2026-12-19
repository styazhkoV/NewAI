use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Ba,
    Sa,
    Architect,
    Coder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Idle,
    InProgress,
    WaitingApproval,
    Approved,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub temperature: f32,
    pub top_p: f32,
    pub system_prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RolesAndStatusesResponse {
    pub roles: Vec<Role>,
    pub statuses: Vec<StageStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchProfileRequest {
    pub profile_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectivePromptRequest {
    pub profile_id: String,
    pub session_id: String,
    pub system_prompt_override: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectivePromptResponse {
    pub profile_id: String,
    pub effective_system_prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovedArtifactRequest {
    pub session_id: String,
    pub stage_role: Role,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactResponse {
    pub artifact_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartStreamRequest {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamResponse {
    pub session_id: String,
    pub started: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelStreamRequest {
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelStreamResponse {
    pub session_id: String,
    pub cancelled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandRequest {
    pub session_id: String,
    pub command: String,
    pub arguments: Vec<String>,
    pub working_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Error, Serialize, Deserialize, PartialEq, Eq)]
pub enum BridgeError {
    #[error("profile not found: {0}")]
    ProfileNotFound(String),
    #[error("session not found: {0}")]
    SessionNotFound(String),
    #[error("artifact not found: {0}")]
    ArtifactNotFound(String),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("command is not allowed: {0}")]
    CommandNotAllowed(String),
}
