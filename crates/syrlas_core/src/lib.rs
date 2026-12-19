pub mod agents;
pub mod llm;

#[cfg(test)]
mod tests {
    use crate::agents::profiles::{AgentProfile, AgentRole};
    use crate::llm::config::QwenCoderConfig;

    #[test]
    fn default_qwen_coder_config_is_loopback() {
        let cfg = QwenCoderConfig::default();
        assert!(cfg.base_url.starts_with("http://127.0.0.1"));
        assert!(cfg.ctx_size >= 4096);
    }

    #[test]
    fn agent_profile_override_takes_precedence() {
        let mut profile = AgentProfile::for_role(AgentRole::Coder);
        profile.custom_prompt_override = Some("Custom coder prompt".into());
        let prompt = profile.effective_system_prompt(Some("OpenAPI spec"));
        assert!(prompt.starts_with("Custom coder prompt"));
        assert!(prompt.contains("OpenAPI spec"));
    }
}
