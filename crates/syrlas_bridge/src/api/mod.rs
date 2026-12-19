use crate::frb_generated::StreamSink;
use syrlas_core::llm::{
    client::{ChatMessage, LlamaClient, StreamChunk},
    config::QwenCoderConfig,
};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

pub async fn ping_core() -> String {
    "SyrlasAI Rust Core ready".to_string()
}

pub async fn check_llama_health(base_url: String) -> Result<(), String> {
    let mut cfg = QwenCoderConfig::default();
    cfg.base_url = base_url;
    let client = LlamaClient::new(cfg).map_err(|e| e.to_string())?;
    client.health().await.map_err(|e| e.to_string())
}

pub async fn stream_coder_prompt(
    prompt: String,
    sink: StreamSink<String>,
) -> Result<(), String> {
    let cfg = QwenCoderConfig::default();
    let client = LlamaClient::new(cfg).map_err(|e| e.to_string())?;
    let (tx, mut rx) = mpsc::channel(64);
    let cancel = CancellationToken::new();

    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: prompt,
    }];

    let handle = tokio::spawn(async move {
        client.stream_chat(messages, tx, cancel).await
    });

    while let Some(item) = rx.recv().await {
        match item {
            Ok(StreamChunk::Delta(text)) => {
                let _ = sink.add(text);
            }
            Ok(StreamChunk::Done) => break,
            Err(e) => return Err(e.to_string()),
        }
    }

    let _ = handle.await;
    Ok(())
}