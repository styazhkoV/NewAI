use crate::llm::{config::QwenCoderConfig, error::LlmError};
use std::process::Stdio;
use tokio::process::{Child, Command};

pub struct LlamaServerProcess {
    child: Option<Child>,
}

impl LlamaServerProcess {
    pub fn start(cfg: &QwenCoderConfig, port: u16) -> Result<Self, LlmError> {
        if !cfg.gguf_path.exists() {
            return Err(LlmError::InvalidConfig(format!(
                "gguf file not found: {}",
                cfg.gguf_path.display()
            )));
        }

        let mut cmd = Command::new("llama-server");
        cmd.arg("-m")
            .arg(&cfg.gguf_path)
            .arg("-c")
            .arg(cfg.ctx_size.to_string())
            .arg("-ngl")
            .arg(cfg.n_gpu_layers.to_string())
            .arg("--host")
            .arg("127.0.0.1")
            .arg("--port")
            .arg(port.to_string())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child = cmd.spawn().map_err(|e| LlmError::Process(e.to_string()))?;
        Ok(Self { child: Some(child) })
    }

    pub async fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
    }
}

impl Drop for LlamaServerProcess {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
        }
    }
}