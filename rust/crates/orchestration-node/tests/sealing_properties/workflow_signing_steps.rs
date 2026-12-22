use proptest::prelude::*;
use serde_json::{Value, json};

use crate::sealing_properties::workflow_view_properties::step_task_strategy;
use crate::support::command_builders::PreparedWorkspace;
use crate::work_command_properties::workflow_desk::{
    create_workflow, run_on_workflow, save_workflow,
};

const BUILD_TASK: &str = "build";
const SIGN_COMMAND: &str = "sign_workflow";

#[derive(Debug)]
pub struct TaskChange {
    pub plan_task: String,
    pub changed_task: String,
}

#[derive(Debug)]
pub struct SignedWorkflow {
    pub created: Value,
    pub workflow_id: Value,
    pub signed: Value,
}

fn build_task_change(
    (plan_task, changed_task): (String, String),
) -> Option<TaskChange> {
    if plan_task == changed_task {
        return None;
    }
    Some(TaskChange {
        plan_task,
        changed_task,
    })
}

pub fn task_change_strategy() -> impl Strategy<Value = TaskChange> {
    (step_task_strategy(), step_task_strategy())
        .prop_filter_map("the task changes", build_task_change)
}

pub fn create_and_sign(
    prepared: &PreparedWorkspace,
    plan_task: &str,
) -> Result<SignedWorkflow, String> {
    let created = create_workflow(prepared, plan_task, BUILD_TASK)?;
    let workflow_id = created["workflow"]["id"].clone();
    let signed =
        run_on_workflow(&prepared.device, SIGN_COMMAND, &workflow_id)?;
    Ok(SignedWorkflow {
        created,
        workflow_id,
        signed,
    })
}

pub fn save_changed_plan_task(
    prepared: &PreparedWorkspace,
    signed: &Value,
    changed_task: &str,
) -> Result<Value, String> {
    let mut changed_workflow = signed["workflow"].clone();
    changed_workflow["agents"][0]["task"] = json!(changed_task);
    save_workflow(prepared, &prepared.workspace_id, &changed_workflow)
}

pub fn sign_then_change(
    prepared: &PreparedWorkspace,
    task_change: &TaskChange,
) -> Result<(Value, Value), String> {
    let signing = create_and_sign(prepared, &task_change.plan_task)?;
    let saved = save_changed_plan_task(
        prepared,
        &signing.signed,
        &task_change.changed_task,
    )?;
    Ok((signing.signed, saved))
}
