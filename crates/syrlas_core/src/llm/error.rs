use thiserror::Error;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("invalid config: {0}")]
    InvalidConfig(String),
    #[error("llama-server is not healthy: {0}")]
    Unhealthy(String),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("json parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("process error: {0}")]
    Process(String),
    #[error("request cancelled")]
    Cancelled,
}