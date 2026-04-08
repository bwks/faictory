use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskDispatch {
    pub task_id: String,
    pub factory_id: String,
    pub prompt: String,
    pub workdir: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskAccepted {
    pub task_id: String,
    pub agent_name: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskProgress {
    pub task_id: String,
    pub agent_name: String,
    pub message: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskCompleted {
    pub task_id: String,
    pub agent_name: String,
    pub summary: String,
    pub files_changed: Vec<String>,
    pub commit_sha: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskFailed {
    pub task_id: String,
    pub agent_name: String,
    pub error: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AgentReady {
    pub agent_name: String,
    pub factory_id: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AgentHeartbeat {
    pub agent_name: String,
    pub factory_id: String,
    pub timestamp: String,
}
