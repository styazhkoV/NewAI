use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct QwenCoderConfig {
    pub base_url: String,          // например "http://127.0.0.1:8080"
    pub model_alias: String,       // например "qwen-coder"
    pub gguf_path: PathBuf,        // путь к локальному .gguf
    pub ctx_size: u32,             // например 16384 или 32768
    pub n_gpu_layers: i32,         // -1 или нужное число слоёв под Vulkan
    pub temperature: f32,          // например 0.2 для кода
    pub max_tokens: u32,
    pub request_timeout_secs: u64,
}

impl Default for QwenCoderConfig {
    fn default() -> Self {
        Self {
            base_url: "http://127.0.0.1:8080".to_string(),
            model_alias: "qwen-coder".to_string(),
            gguf_path: PathBuf::from("models/qwen2.5-coder-7b-instruct-q4_k_m.gguf"),
            ctx_size: 16384,
            n_gpu_layers: 99,
            temperature: 0.2,
            max_tokens: 2048,
            request_timeout_secs: 120,
        }
    }
}