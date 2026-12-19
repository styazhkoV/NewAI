Set-Location C:\src\projects\SyrlasAI-Studio

$repoCode = @'
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub title: String,
    pub active_agent_role: String,
    pub system_prompt_override: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentContextRecord {
    pub id: String,
    pub session_id: String,
    pub stage: String,
    pub source_agent_role: String,
    pub artifact_id: Option<String>,
    pub summary_content: String,
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoError {
    InvalidInput,
    Database,
}

impl std::fmt::Display for RepoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput => write!(f, "invalid input parameter"),
            Self::Database => write!(f, "sqlite repository error"),
        }
    }
}

impl std::error::Error for RepoError {}

/// Базовый контракт репозитория поверх SQLite (подключается к `rusqlite` или `sqlx` в `syrlas_core`).
pub struct AgentsRepository {
    pub db_path: String,
}

impl AgentsRepository {
    pub fn new(db_path: impl AsRef<Path>) -> Self {
        Self {
            db_path: db_path.as_ref().to_string_lossy().into_owned(),
        }
    }

    pub fn build_upsert_session_sql() -> &'static str {
        "INSERT INTO sessions (id, title, active_agent_role, system_prompt_override)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET
             title = excluded.title,
             active_agent_role = excluded.active_agent_role,
             system_prompt_override = excluded.system_prompt_override,
             updated_at = datetime('now')"
    }

    pub fn build_set_role_and_override_sql() -> &'static str {
        "UPDATE sessions
         SET active_agent_role = ?2,
             system_prompt_override = ?3,
             updated_at = datetime('now')
         WHERE id = ?1"
    }

    pub fn build_deactivate_stage_contexts_sql() -> &'static str {
        "UPDATE agent_contexts
         SET is_active = 0
         WHERE session_id = ?1 AND stage = ?2 AND is_active = 1"
    }

    pub fn build_insert_agent_context_sql() -> &'static str {
        "INSERT INTO agent_contexts (
             id, session_id, stage, source_agent_role, artifact_id, summary_content, is_active
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)"
    }

    pub fn build_latest_active_context_sql() -> &'static str {
        "SELECT id, session_id, stage, source_agent_role, artifact_id, summary_content, is_active, created_at
         FROM agent_contexts
         WHERE session_id = ?1 AND stage = ?2 AND is_active = 1
         ORDER BY created_at DESC
         LIMIT 1"
    }

    pub fn validate_stage(stage: &str) -> Result<&'static str, RepoError> {
        match stage {
            "BUSINESS_REQUIREMENTS" => Ok("BUSINESS_REQUIREMENTS"),
            "TECHNICAL_SPEC" => Ok("TECHNICAL_SPEC"),
            "ARCHITECTURE" => Ok("ARCHITECTURE"),
            _ => Err(RepoError::InvalidInput),
        }
    }

    pub fn validate_role(role: &str) -> Result<&'static str, RepoError> {
        match role {
            "BA" => Ok("BA"),
            "SA" => Ok("SA"),
            "ARCHITECT" => Ok("ARCHITECT"),
            "CODER" => Ok("CODER"),
            _ => Err(RepoError::InvalidInput),
        }
    }
} 


$target = Join-Path (Get-Location) "crates\syrlas_core\src\storage\agents_repo.rs"
[System.IO.File]::WriteAllText($target, $repoCode, [System.Text.UTF8Encoding]::new($false))