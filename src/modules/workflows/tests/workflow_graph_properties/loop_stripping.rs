use agon_modules::workflows::{AgentConnection, Workflow};

use crate::support::business_rules::workflow_strategies::workflow_from_parts;

pub fn strip_loops(workflow: &Workflow) -> Workflow {
    let forward: Vec<AgentConnection> = workflow
        .connections
        .iter()
        .filter(|connection| !connection.is_loop())
        .cloned()
        .collect();
    workflow_from_parts(workflow.agents.clone(), forward)
}
