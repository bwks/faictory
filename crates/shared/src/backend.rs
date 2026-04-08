use std::path::Path;

use async_trait::async_trait;

use crate::error::FaictoryError;

#[derive(Debug)]
pub struct BackendResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub files_changed: Vec<String>,
}

pub type ProgressCallback = Box<dyn Fn(&str) + Send + Sync>;

#[async_trait]
pub trait AgentBackend: Send + Sync {
    fn name(&self) -> &str;

    async fn execute(
        &self,
        prompt: &str,
        workdir: &Path,
        on_progress: Option<ProgressCallback>,
    ) -> Result<BackendResult, FaictoryError>;
}
