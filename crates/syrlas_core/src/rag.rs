use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

use crate::error::CoreError;
use crate::repositories::{DocumentChunkRecord, Repositories};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    Code,
    Document,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkMetadata {
    pub path: Option<String>,
    pub page: Option<i64>,
    pub chunk_index: usize,
    pub kind: DocumentKind,
}

pub fn chunk_document(
    kind: DocumentKind,
    path: Option<&str>,
    page: Option<i64>,
    content: &str,
) -> Vec<ChunkMetadataAndText> {
    match kind {
        DocumentKind::Code => chunk_code(path, page, content),
        DocumentKind::Document => chunk_text(path, page, content, 1200, 150),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkMetadataAndText {
    pub metadata: ChunkMetadata,
    pub content: String,
    pub content_hash: String,
}

fn chunk_code(path: Option<&str>, page: Option<i64>, content: &str) -> Vec<ChunkMetadataAndText> {
    const LINES_PER_CHUNK: usize = 80;
    let lines: Vec<&str> = content.lines().collect();
    let mut chunks = Vec::new();
    for (chunk_index, block) in lines.chunks(LINES_PER_CHUNK).enumerate() {
        let text = block.join("\n");
        chunks.push(build_chunk(
            DocumentKind::Code,
            path,
            page,
            chunk_index,
            text,
        ));
    }
    chunks
}

fn chunk_text(
    path: Option<&str>,
    page: Option<i64>,
    content: &str,
    size: usize,
    overlap: usize,
) -> Vec<ChunkMetadataAndText> {
    let chars: Vec<char> = content.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    let mut chunks = Vec::new();
    let mut start = 0usize;
    let mut chunk_index = 0usize;
    while start < chars.len() {
        let end = (start + size).min(chars.len());
        let text: String = chars[start..end].iter().collect();
        chunks.push(build_chunk(
            DocumentKind::Document,
            path,
            page,
            chunk_index,
            text,
        ));
        if end == chars.len() {
            break;
        }
        start = end.saturating_sub(overlap);
        chunk_index += 1;
    }
    chunks
}

fn build_chunk(
    kind: DocumentKind,
    path: Option<&str>,
    page: Option<i64>,
    chunk_index: usize,
    content: String,
) -> ChunkMetadataAndText {
    let hash = Sha256::digest(content.as_bytes());
    ChunkMetadataAndText {
        metadata: ChunkMetadata {
            path: path.map(str::to_string),
            page,
            chunk_index,
            kind,
        },
        content_hash: format!("{hash:x}"),
        content,
    }
}

pub fn index_chunks(
    repositories: &Repositories,
    session_id: &str,
    chunks: &[ChunkMetadataAndText],
) -> Result<usize, CoreError> {
    let mut indexed = 0usize;
    for chunk in chunks {
        let metadata_json = serde_json::to_string(&chunk.metadata)?;
        let record = DocumentChunkRecord {
            id: 0,
            session_id: Some(session_id.to_string()),
            document_kind: format!("{:?}", chunk.metadata.kind).to_lowercase(),
            path: chunk.metadata.path.clone(),
            page: chunk.metadata.page,
            chunk_index: chunk.metadata.chunk_index as i64,
            content: chunk.content.clone(),
            content_hash: chunk.content_hash.clone(),
            metadata_json,
        };
        repositories.insert_document_chunk(&record)?;
        indexed += 1;
    }
    Ok(indexed)
}

pub fn select_context(
    repositories: &Repositories,
    session_id: &str,
    query: &str,
    max_tokens: usize,
) -> Result<String, CoreError> {
    let limit = 50usize;
    let chunks = repositories.search_document_chunks(session_id, query, limit)?;
    let mut selected = Vec::new();
    let mut used_characters = 0usize;
    let max_characters = max_tokens.saturating_mul(4);
    let mut seen = HashSet::new();

    for chunk in chunks {
        if !seen.insert(chunk.content_hash.clone()) {
            continue;
        }
        if used_characters + chunk.content.len() > max_characters {
            let remaining = max_characters.saturating_sub(used_characters);
            if remaining == 0 {
                break;
            }
            let truncated: String = chunk.content.chars().take(remaining).collect();
            if !truncated.is_empty() {
                selected.push(truncated);
            }
            break;
        }
        used_characters += chunk.content.len();
        selected.push(chunk.content);
    }

    Ok(selected.join("\n\n"))
}
