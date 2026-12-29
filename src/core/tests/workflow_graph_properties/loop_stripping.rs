use orchestration_core::workflow::{AgentConnection, Workflow};

use crate::workflow_strategies::workflow_from_parts;

pub fn strip_loops(workflow: &Workflow) -> Workflow {
    let forward: Vec<AgentConnection> = workflow
        .connections
        .iter()
        .filter(|connection| !connection.is_loop())
        .cloned()
        .collect();
    workflow_from_parts(workflow.agents.clone(), forward)
}
