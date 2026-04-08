use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct FactoryConfig {
    pub name: String,
    pub nats_url: Option<String>,
    pub output: OutputConfig,
    pub agents: Vec<AgentConfig>,
    pub task: Option<TaskConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OutputConfig {
    pub git_repo_path: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AgentConfig {
    pub name: String,
    pub image: String,
    pub version: Option<String>,
    pub cpu: Option<u8>,
    pub memory: Option<u16>,
    pub backend: BackendConfig,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BackendConfig {
    #[serde(rename = "type")]
    pub backend_type: String,
    pub settings: Option<toml::Value>,
    pub env: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TaskConfig {
    pub prompt: String,
    pub workdir: Option<String>,
}
