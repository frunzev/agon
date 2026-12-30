use orchestration_requirements::feature_model::DataTable;
use serde_json::{Value, json};

use crate::support::requirements::fleet_work::CLAUDE_CODE_KIND;
use crate::support::requirements::fleet_workflows::{
    WorkflowAgentPlan, WorkflowPlan, all_workspaces, create_workflow,
    only_workspace,
};
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflows_world::WorkflowsWorld;

pub fn read_table_rows(
    table: &DataTable,
    expected_header: &[&str],
) -> Result<Vec<Vec<String>>, String> {
    let (header, rows) = table.split_first().ok_or("the table is empty")?;
    if header != expected_header {
        return Err(format!("the table header is {header:?}"));
    }
    Ok(rows.to_vec())
}

pub fn any_free_runner() -> Value {
    json!({ "kind": "any_free_runner" })
}

pub fn plan_agents(
    world: &mut WorkflowsWorld,
    labels: &[String],
) -> Vec<WorkflowAgentPlan> {
    let mut agents = Vec::new();
    for label in labels {
        agents.push(world.plan_agent(
            label,
            CLAUDE_CODE_KIND,
            any_free_runner(),
        ));
    }
    agents
}

pub struct WorkflowRequest<'request> {
    pub label: &'request str,
    pub workspace_label: Option<&'request str>,
    pub agents: &'request [WorkflowAgentPlan],
    pub connections: Vec<Value>,
}

pub fn request_workflow(
    world: &mut WorkflowsWorld,
    request: WorkflowRequest<'_>,
) -> Result<String, String> {
    let (workspace_id, availability) = match request.workspace_label {
        Some(workspace_label) => {
            let workspace_id = world.workspace_id(workspace_label)?;
            let availability = only_workspace(&workspace_id);
            (workspace_id, availability)
        }
        None => (world.fleet()?.workspace_id.clone(), all_workspaces()),
    };
    let name = convert_label_to_step_name(request.label);
    let plan = WorkflowPlan {
        workspace_id: &workspace_id,
        name: &name,
        availability,
        agents: request.agents,
        connections: request.connections,
    };
    create_workflow(world.fleet()?, &plan)
}
