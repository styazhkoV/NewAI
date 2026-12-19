use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentRole {
    Ba,
    Sa,
    Architect,
    Coder,
}

impl AgentRole {
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::Ba => "BA",
            Self::Sa => "SA",
            Self::Architect => "ARCHITECT",
            Self::Coder => "CODER",
        }
    }

    pub fn next_stage(self) -> Option<Self> {
        match self {
            Self::Ba => Some(Self::Sa),
            Self::Sa => Some(Self::Architect),
            Self::Architect => Some(Self::Coder),
            Self::Coder => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentProfile {
    pub role: AgentRole,
    pub temperature: f32,
    pub top_p: f32,
    pub base_system_prompt: String,
    pub custom_prompt_override: Option<String>,
}

impl AgentProfile {
    pub fn for_role(role: AgentRole) -> Self {
        match role {
            AgentRole::Ba => Self {
                role,
                temperature: 0.6,
                top_p: 0.90,
                base_system_prompt: "Ты — Senior Business Analyst. Собери требования, риски и User Stories.".into(),
                custom_prompt_override: None,
            },
            AgentRole::Sa => Self {
                role,
                temperature: 0.2,
                top_p: 0.85,
                base_system_prompt: "Ты — Senior System Analyst. Сформируй OpenAPI 3.0 и схему БД.".into(),
                custom_prompt_override: None,
            },
            AgentRole::Architect => Self {
                role,
                temperature: 0.1,
                top_p: 0.90,
                base_system_prompt: "Ты — Principal Architect. Спроектируй модули, контракты и CQRS-потоки.".into(),
                custom_prompt_override: None,
            },
            AgentRole::Coder => Self {
                role,
                temperature: 0.0,
                top_p: 0.95,
                base_system_prompt: "Ты — Senior Coder. Пиши чистый компилируемый код строго по спецификации.".into(),
                custom_prompt_override: None,
            },
        }
    }

    pub fn effective_system_prompt(&self, previous_artifact: Option<&str>) -> String {
        let base = self
            .custom_prompt_override
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.base_system_prompt);

        match previous_artifact {
            Some(ctx) if !ctx.trim().is_empty() => {
                format!("{base}\n\n---\nУтверждённый артефакт предыдущего этапа:\n{ctx}")
            }
            _ => base.to_string(),
        }
    }
}
