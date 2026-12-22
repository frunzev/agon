use orchestration_api::work::RunAssignment;
use serde_json::Value;

use crate::support::drafting_desk::DraftingDesk;
use crate::work_command_properties::agent_desk::{
    PLAN_AGENT_ID, change_command, create_two_step_workflow, fill_command,
    queue_and_claim,
};

const PLAN_STEP_TASK: &str = "Plan it";
const BUILD_STEP_TASK: &str = "Build it";

#[derive(Debug)]
pub struct ClaimedWorkflowTask {
    pub workflow: Value,
    pub reply: Value,
    pub assignment: RunAssignment,
}

pub fn claim_change_of_workflow(
    desk: &DraftingDesk,
    workflow: Value,
    request: &str,
    agent: &str,
) -> Result<ClaimedWorkflowTask, String> {
    let command = change_command(desk, &workflow["id"], request, agent);
    let (reply, assignment) = queue_and_claim(desk, &command)?;
    Ok(ClaimedWorkflowTask {
        workflow,
        reply,
        assignment,
    })
}

pub fn claim_change_of_new_workflow(
    desk: &DraftingDesk,
    request: &str,
    agent: &str,
) -> Result<ClaimedWorkflowTask, String> {
    let workflow =
        create_two_step_workflow(desk, PLAN_STEP_TASK, BUILD_STEP_TASK)?;
    claim_change_of_workflow(desk, workflow, request, agent)
}

pub fn claim_plan_fill_of_new_workflow(
    desk: &DraftingDesk,
    plan_task: &str,
    build_task: &str,
) -> Result<ClaimedWorkflowTask, String> {
    let workflow = create_two_step_workflow(desk, plan_task, build_task)?;
    let command = fill_command(desk, &workflow["id"], PLAN_AGENT_ID);
    let (reply, assignment) = queue_and_claim(desk, &command)?;
    Ok(ClaimedWorkflowTask {
        workflow,
        reply,
        assignment,
    })
}
