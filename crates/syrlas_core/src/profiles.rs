use crate::error::CoreError;
use crate::repositories::Repositories;
use std::collections::HashMap;
use syrlas_bridge::{Profile, Role, StageStatus};

#[derive(Clone)]
pub struct ProfileService {
    profiles: HashMap<String, Profile>,
    active_profile_id: Option<String>,
    repositories: Repositories,
}

impl ProfileService {
    pub fn new(profiles: Vec<Profile>, repositories: Repositories) -> Self {
        let active_profile_id = profiles.first().map(|profile| profile.id.clone());
        Self {
            profiles: profiles
                .into_iter()
                .map(|profile| (profile.id.clone(), profile))
                .collect(),
            active_profile_id,
            repositories,
        }
    }

    pub fn roles_and_statuses(&self) -> (Vec<Role>, Vec<StageStatus>) {
        (
            vec![Role::Ba, Role::Sa, Role::Architect, Role::Coder],
            vec![
                StageStatus::Idle,
                StageStatus::InProgress,
                StageStatus::WaitingApproval,
                StageStatus::Approved,
                StageStatus::Cancelled,
                StageStatus::Failed,
            ],
        )
    }

    pub fn list_profiles(&self) -> Vec<Profile> {
        let mut profiles: Vec<Profile> = self.profiles.values().cloned().collect();
        profiles.sort_by(|left, right| left.id.cmp(&right.id));
        profiles
    }

    pub fn switch_profile(
        &mut self,
        session_id: &str,
        profile_id: &str,
    ) -> Result<Profile, CoreError> {
        let profile = self
            .profiles
            .get(profile_id)
            .cloned()
            .ok_or_else(|| CoreError::ProfileNotFound(profile_id.to_string()))?;
        self.repositories
            .set_active_profile(session_id, profile_id)?;
        self.active_profile_id = Some(profile_id.to_string());
        Ok(profile)
    }

    pub fn effective_prompt(
        &self,
        session_id: &str,
        profile_id: &str,
        system_prompt_override: Option<&str>,
    ) -> Result<String, CoreError> {
        let profile = self
            .profiles
            .get(profile_id)
            .ok_or_else(|| CoreError::ProfileNotFound(profile_id.to_string()))?;
        let override_text = system_prompt_override
            .map(str::trim)
            .filter(|text| !text.is_empty());
        let base = override_text.unwrap_or(profile.system_prompt.as_str());

        let artifact_context = self
            .repositories
            .approved_artifacts(session_id)?
            .into_iter()
            .map(|artifact| {
                format!(
                    "## Approved artifact: {}\n{}",
                    artifact.title, artifact.content
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");

        if artifact_context.is_empty() {
            Ok(base.to_string())
        } else {
            Ok(format!(
                "{base}\n\n# Approved stage context\n{artifact_context}"
            ))
        }
    }

    pub fn active_profile_id(&self) -> Option<&str> {
        self.active_profile_id.as_deref()
    }
}
