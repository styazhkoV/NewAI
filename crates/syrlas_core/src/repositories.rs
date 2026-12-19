use crate::db::Database;
use crate::error::CoreError;
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub title: String,
    pub status: String,
    pub active_profile_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageRecord {
    pub id: i64,
    pub session_id: String,
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    pub id: i64,
    pub session_id: String,
    pub stage_role: String,
    pub title: String,
    pub content: String,
    pub approved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunkRecord {
    pub id: i64,
    pub session_id: Option<String>,
    pub document_kind: String,
    pub path: Option<String>,
    pub page: Option<i64>,
    pub chunk_index: i64,
    pub content: String,
    pub content_hash: String,
    pub metadata_json: String,
}

#[derive(Clone)]
pub struct Repositories {
    db: Database,
}

impl Repositories {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn create_session(&self, id: &str, title: &str) -> Result<(), CoreError> {
        self.db.connection()?.execute(
            "INSERT INTO sessions(id, title, status) VALUES (?1, ?2, 'idle')",
            params![id, title],
        )?;
        Ok(())
    }

    pub fn get_session(&self, id: &str) -> Result<SessionRecord, CoreError> {
        let connection = self.db.connection()?;
        connection
            .query_row(
                "SELECT id, title, status, active_profile_id FROM sessions WHERE id = ?1",
                params![id],
                |row| {
                    Ok(SessionRecord {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        status: row.get(2)?,
                        active_profile_id: row.get(3)?,
                    })
                },
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => CoreError::SessionNotFound(id.to_string()),
                other => CoreError::Database(other),
            })
    }

    pub fn set_active_profile(&self, session_id: &str, profile_id: &str) -> Result<(), CoreError> {
        let connection = self.db.connection()?;
        let changed = connection.execute(
            "UPDATE sessions SET active_profile_id = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE id = ?2",
            params![profile_id, session_id],
        )?;
        if changed == 0 {
            return Err(CoreError::SessionNotFound(session_id.to_string()));
        }
        Ok(())
    }

    pub fn add_message(
        &self,
        session_id: &str,
        role: &str,
        content: &str,
    ) -> Result<i64, CoreError> {
        let connection = self.db.connection()?;
        connection.execute(
            "INSERT INTO messages(session_id, role, content) VALUES (?1, ?2, ?3)",
            params![session_id, role, content],
        )?;
        Ok(connection.last_insert_rowid())
    }

    pub fn add_artifact(
        &self,
        session_id: &str,
        stage_role: &str,
        title: &str,
        content: &str,
    ) -> Result<i64, CoreError> {
        let connection = self.db.connection()?;
        connection.execute(
            "INSERT INTO artifacts(session_id, stage_role, title, content, approved) VALUES (?1, ?2, ?3, ?4, 1)",
            params![session_id, stage_role, title, content],
        )?;
        Ok(connection.last_insert_rowid())
    }

    pub fn approved_artifacts(&self, session_id: &str) -> Result<Vec<ArtifactRecord>, CoreError> {
        let connection = self.db.connection()?;
        let mut statement = connection.prepare(
            "SELECT id, session_id, stage_role, title, content, approved FROM artifacts
             WHERE session_id = ?1 AND approved = 1 ORDER BY id",
        )?;
        let rows = statement.query_map(params![session_id], |row| {
            let approved: i64 = row.get(5)?;
            Ok(ArtifactRecord {
                id: row.get(0)?,
                session_id: row.get(1)?,
                stage_role: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                approved: approved == 1,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Database)
    }

    pub fn insert_document_chunk(&self, chunk: &DocumentChunkRecord) -> Result<i64, CoreError> {
        let connection = self.db.connection()?;
        connection.execute(
            "INSERT INTO document_chunks
             (session_id, document_kind, path, page, chunk_index, content, content_hash, metadata_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(session_id, content_hash) DO NOTHING",
            params![
                chunk.session_id,
                chunk.document_kind,
                chunk.path,
                chunk.page,
                chunk.chunk_index,
                chunk.content,
                chunk.content_hash,
                chunk.metadata_json
            ],
        )?;
        Ok(connection.last_insert_rowid())
    }

    pub fn search_document_chunks(
        &self,
        session_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<DocumentChunkRecord>, CoreError> {
        let connection = self.db.connection()?;
        let mut statement = connection.prepare(
            "SELECT dc.id, dc.session_id, dc.document_kind, dc.path, dc.page,
                    dc.chunk_index, dc.content, dc.content_hash, dc.metadata_json
             FROM document_chunks_fts f
             JOIN document_chunks dc ON dc.id = f.rowid
             WHERE document_chunks_fts MATCH ?1 AND dc.session_id = ?2
             LIMIT ?3",
        )?;
        let rows = statement.query_map(params![query, session_id, limit], |row| {
            Ok(DocumentChunkRecord {
                id: row.get(0)?,
                session_id: row.get(1)?,
                document_kind: row.get(2)?,
                path: row.get(3)?,
                page: row.get(4)?,
                chunk_index: row.get(5)?,
                content: row.get(6)?,
                content_hash: row.get(7)?,
                metadata_json: row.get(8)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::Database)
    }

    pub fn save_agent_context(
        &self,
        session_id: &str,
        artifact_id: Option<i64>,
        stage_role: &str,
        context_text: &str,
        token_budget: usize,
    ) -> Result<i64, CoreError> {
        let connection = self.db.connection()?;
        connection.execute(
            "INSERT INTO agent_contexts
             (session_id, source_artifact_id, stage_role, context_text, token_budget)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                session_id,
                artifact_id,
                stage_role,
                context_text,
                token_budget as i64
            ],
        )?;
        Ok(connection.last_insert_rowid())
    }

    pub fn latest_agent_context(
        &self,
        session_id: &str,
        stage_role: &str,
    ) -> Result<Option<String>, CoreError> {
        let connection = self.db.connection()?;
        let mut statement = connection.prepare(
            "SELECT context_text FROM agent_contexts
             WHERE session_id = ?1 AND stage_role = ?2
             ORDER BY id DESC LIMIT 1",
        )?;
        let mut rows = statement.query(params![session_id, stage_role])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }
}
