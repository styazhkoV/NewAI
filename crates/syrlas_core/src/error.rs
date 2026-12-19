use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("profile not found: {0}")]
    ProfileNotFound(String),
    #[error("session not found: {0}")]
    SessionNotFound(String),
    #[error("artifact not found: {0}")]
    ArtifactNotFound(String),
    #[error("command not allowed: {0}")]
    CommandNotAllowed(String),
    #[error("working directory is outside workspace: {0}")]
    WorkingDirectoryOutsideWorkspace(String),
    #[error("invalid path traversal: {0}")]
    PathTraversal(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
