pub mod llm;

#[cfg(test)]
mod tests {
    use crate::llm::config::QwenCoderConfig;

    #[test]
    fn default_qwen_coder_config_is_loopback() {
        let cfg = QwenCoderConfig::default();
        assert!(cfg.base_url.starts_with("http://127.0.0.1"));
        assert!(cfg.ctx_size >= 4096);
    }
}