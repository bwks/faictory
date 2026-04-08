pub mod claude_code;

use faictory_shared::backend::AgentBackend;
use faictory_shared::config::BackendConfig;
use faictory_shared::error::FaictoryError;

pub fn create_backend(config: &BackendConfig) -> Result<Box<dyn AgentBackend>, FaictoryError> {
    match config.backend_type.as_str() {
        "claude_code" => Ok(Box::new(claude_code::ClaudeCodeBackend::from_config(config)?)),
        other => Err(FaictoryError::Backend(format!(
            "unknown backend type: {other}"
        ))),
    }
}
