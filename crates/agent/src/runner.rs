pub struct TaskRunner {
    pub factory_id: String,
    pub agent_name: String,
}

impl TaskRunner {
    pub fn new(factory_id: String, agent_name: String) -> Self {
        Self {
            factory_id,
            agent_name,
        }
    }
}
