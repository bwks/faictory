use std::path::Path;

use async_trait::async_trait;

use faictory_shared::backend::{AgentBackend, BackendResult, ProgressCallback};
use faictory_shared::config::BackendConfig;
use faictory_shared::error::FaictoryError;

pub struct ClaudeCodeBackend {
    pub model: Option<String>,
    pub dangerously_skip_permissions: bool,
}

impl ClaudeCodeBackend {
    pub fn from_config(_config: &BackendConfig) -> Result<Self, FaictoryError> {
        Ok(Self {
            model: None,
            dangerously_skip_permissions: true,
        })
    }
}

#[async_trait]
impl AgentBackend for ClaudeCodeBackend {
    fn name(&self) -> &str {
        "claude_code"
    }

    async fn execute(
        &self,
        _prompt: &str,
        _workdir: &Path,
        _on_progress: Option<ProgressCallback>,
    ) -> Result<BackendResult, FaictoryError> {
        todo!("implement claude code execution")
    }
}
