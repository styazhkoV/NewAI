use crate::error::CoreError;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Default)]
pub struct StreamController {
    sessions: Arc<Mutex<HashMap<String, CancellationToken>>>,
}

impl StreamController {
    pub fn start(&self, session_id: &str) -> Result<CancellationToken, CoreError> {
        let token = CancellationToken::new();
        let mut sessions = self.sessions.lock().map_err(|_| {
            CoreError::InvalidRequest("stream controller lock is poisoned".to_string())
        })?;
        sessions.insert(session_id.to_string(), token.clone());
        Ok(token)
    }

    pub fn cancel(&self, session_id: &str) -> Result<bool, CoreError> {
        let mut sessions = self.sessions.lock().map_err(|_| {
            CoreError::InvalidRequest("stream controller lock is poisoned".to_string())
        })?;
        let Some(token) = sessions.remove(session_id) else {
            return Ok(false);
        };
        token.cancel();
        Ok(true)
    }

    pub fn token(&self, session_id: &str) -> Result<Option<CancellationToken>, CoreError> {
        let sessions = self.sessions.lock().map_err(|_| {
            CoreError::InvalidRequest("stream controller lock is poisoned".to_string())
        })?;
        Ok(sessions.get(session_id).cloned())
    }
}
