use crate::llm::{config::QwenCoderConfig, error::LlmError};
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,    // "system" | "user" | "assistant"
    pub content: String,
}

#[derive(Debug, Clone)]
pub enum StreamChunk {
    Delta(String),
    Done,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Deserialize)]
struct StreamResponse {
    choices: Vec<StreamChoice>,
}

#[derive(Deserialize)]
struct StreamChoice {
    delta: DeltaContent,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct DeltaContent {
    content: Option<String>,
}

pub struct LlamaClient {
    http: Client,
    cfg: QwenCoderConfig,
}

impl LlamaClient {
    pub fn new(cfg: QwenCoderConfig) -> Result<Self, LlmError> {
        if !cfg.base_url.starts_with("http://127.0.0.1") && !cfg.base_url.starts_with("http://localhost") {
            return Err(LlmError::InvalidConfig("only loopback base_url is allowed".into()));
        }
        let http = Client::builder()
            .timeout(Duration::from_secs(cfg.request_timeout_secs))
            .build()?;
        Ok(Self { http, cfg })
    }

    pub async fn health(&self) -> Result<(), LlmError> {
        let url = format!("{}/health", self.cfg.base_url.trim_end_matches('/'));
        let resp = self.http.get(url).send().await?;
        if !resp.status().is_success() {
            return Err(LlmError::Unhealthy(format!("status {}", resp.status())));
        }
        Ok(())
    }

    pub async fn stream_chat(
        &self,
        messages: Vec<ChatMessage>,
        tx: mpsc::Sender<Result<StreamChunk, LlmError>>,
        cancel: CancellationToken,
    ) -> Result<(), LlmError> {
        let url = format!("{}/v1/chat/completions", self.cfg.base_url.trim_end_matches('/'));
        let payload = ChatRequest {
            model: &self.cfg.model_alias,
            messages: &messages,
            stream: true,
            temperature: self.cfg.temperature,
            max_tokens: self.cfg.max_tokens,
        };

        let resp = tokio::select! {
            _ = cancel.cancelled() => return Err(LlmError::Cancelled),
            res = self.http.post(url).json(&payload).send() => res?,
        };

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(LlmError::Unhealthy(format!("HTTP {status}: {body}")));
        }

        let mut stream = resp.bytes_stream();
        let mut buffer = String::new();

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    let _ = tx.send(Err(LlmError::Cancelled)).await;
                    return Err(LlmError::Cancelled);
                }
                item = stream.next() => match item {
                    None => break,
                    Some(Err(e)) => {
                        let err = LlmError::Http(e);
                        let _ = tx.send(Err(LlmError::Unhealthy(err.to_string()))).await;
                        return Err(err);
                    }
                    Some(Ok(bytes)) => {
                        buffer.push_str(&String::from_utf8_lossy(&bytes));
                        while let Some(pos) = buffer.find('\n') {
                            let line = buffer[..pos].trim().to_string();
                            buffer.drain(..=pos);
                            if let Some(data) = line.strip_prefix("data:") {
                                let data = data.trim();
                                if data == "[DONE]" {
                                    let _ = tx.send(Ok(StreamChunk::Done)).await;
                                    return Ok(());
                                }
                                if data.is_empty() {
                                    continue;
                                }
                                let parsed: StreamResponse = serde_json::from_str(data)?;
                                for choice in parsed.choices {
                                    if let Some(delta) = choice.delta.content {
                                        if !delta.is_empty() && tx.send(Ok(StreamChunk::Delta(delta))).await.is_err() {
                                            return Ok(());
                                        }
                                    }
                                    if choice.finish_reason.is_some() {
                                        let _ = tx.send(Ok(StreamChunk::Done)).await;
                                        return Ok(());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let _ = tx.send(Ok(StreamChunk::Done)).await;
        Ok(())
    }
}