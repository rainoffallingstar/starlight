use crate::{session::SessionManager, ui};
use anyhow::Result;
use std::path::Path;

/// Session lifecycle manager wrapper
/// This provides a cleaner interface for session operations
pub struct SessionLifecycleManager {
    session_manager: SessionManager,
}

impl SessionLifecycleManager {
    /// Create a new session lifecycle manager
    pub fn new<P: AsRef<Path>>(base_dir: P) -> Result<Self> {
        Ok(Self {
            session_manager: SessionManager::new(base_dir)?,
        })
    }

    /// Get mutable reference to session manager
    pub fn session_manager(&mut self) -> &mut SessionManager {
        &mut self.session_manager
    }

    /// Get reference to session manager
    pub fn session_manager_ref(&self) -> &SessionManager {
        &self.session_manager
    }

    /// Create a new session with provider and model
    pub fn create_new_session(&mut self, provider_name: &str, model_name: &str) -> Result<String> {
        let session_id = self
            .session_manager
            .new_session(provider_name.to_string(), model_name.to_string())?;

        println!("{}", ui::success("✓ New session created"));
        Ok(session_id)
    }

    /// Get or create current session
    pub fn get_or_create_session(&mut self, provider_name: &str, model_name: &str) -> Result<()> {
        if self.session_manager.current_session().is_none() {
            self.create_new_session(provider_name, model_name)?;
        }
        Ok(())
    }

    /// List all sessions
    pub fn list_sessions(&self) -> Result<Vec<crate::session::SessionInfo>> {
        self.session_manager.list_sessions()
    }
}
