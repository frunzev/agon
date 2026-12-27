use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use crate::fleet::Fleet;
use crate::fleet_text::describe;
use crate::fleet_workflows::{
    WorkflowAgentPlan, WorkflowPlan, all_workspaces, connect_in_order,
    create_task_with_workflow, create_workflow, sign_workflow,
    start_created_task,
};
use crate::waiting::wait_for;

pub const CLAIM_LIMIT: Duration = Duration::from_secs(90);
pub const TASK_DETAILS: &str = "Work on the task";
pub const CLAUDE_CODE_KIND: &str = "claude_code";
pub const STEP_ALLOWED_HOST: &str = "localhost";
const RELEASE_FILE_NAME: &str = "release";
const LOG_REQUEST_FILE_NAME: &str = "log-request";
const PROBE_REQUEST_FILE_NAME: &str = "probe-request";
const CHANGE_REQUEST_FILE_NAME: &str = "change-request";
const RESULT_REQUEST_FILE_NAME: &str = "result-request";
const WRITING_SUFFIX: &str = ".writing";

#[derive(Clone, Debug)]
pub struct PlannedStep {
    pub name: String,
    pub agent_key: String,
}

fn plan_any_runner_agent(step: &PlannedStep) -> WorkflowAgentPlan {
    WorkflowAgentPlan {
        name: step.name.clone(),
        agent_key: step.agent_key.clone(),
        kind: CLAUDE_CODE_KIND.to_owned(),
        runs_on: json!({ "kind": "any_free_runner" }),
        limits: json!({ "allowed_hosts": [STEP_ALLOWED_HOST] }),
    }
}

pub fn start_workflow_task(
    fleet: &Fleet,
    title: &str,
    steps: &[PlannedStep],
) -> Result<String, String> {
    let task_id = create_workflow_task(fleet, title, TASK_DETAILS, steps)?;
    start_created_task(fleet, &task_id)
}

pub fn create_workflow_task(
    fleet: &Fleet,
    title: &str,
    details: &str,
    steps: &[PlannedStep],
) -> Result<String, String> {
    let workflow_id = create_signed_workflow(fleet, steps)?;
    create_task_with_workflow(fleet, title, details, &workflow_id)
}

pub fn create_signed_workflow(
    fleet: &Fleet,
    steps: &[PlannedStep],
) -> Result<String, String> {
    let first_step = steps.first().ok_or("a task needs a step")?;
    let mut agents = Vec::new();
    for step in steps {
        agents.push(plan_any_runner_agent(step));
    }
    let workflow_name = format!("flow-{}", first_step.agent_key);
    let plan = WorkflowPlan {
        workspace_id: &fleet.workspace_id,
        name: &workflow_name,
        availability: all_workspaces(),
        agents: &agents,
        connections: connect_in_order(&agents),
    };
    let workflow_id = create_workflow(fleet, &plan)?;
    sign_workflow(fleet, &workflow_id)?;
    Ok(workflow_id)
}

pub fn show_run(fleet: &Fleet, run_id: &str) -> Result<Value, String> {
    let shown =
        fleet.run(&json!({ "command": "show_run", "run_id": run_id }))?;
    Ok(shown["run"].clone())
}

pub fn find_step<'run>(
    run: &'run Value,
    step_name: &str,
) -> Option<&'run Value> {
    let steps = run["steps"].as_array()?;
    steps.iter().find(|step| step["name"] == step_name)
}

pub fn is_step_running_on(
    run: &Value,
    step_name: &str,
    device_id: &str,
) -> bool {
    find_step(run, step_name).is_some_and(|step| {
        step["status"] == "running" && step["runner"] == device_id
    })
}

pub fn wait_for_step_running_on(
    fleet: &Fleet,
    run_id: &str,
    step_name: &str,
    device_id: &str,
) -> Result<(), String> {
    let description = format!("the step {step_name} to run on {device_id}");
    wait_for(CLAIM_LIMIT, &description, || {
        let run = show_run(fleet, run_id)?;
        Ok(is_step_running_on(&run, step_name, device_id).then_some(()))
    })
}

pub fn wait_for_step_status(
    fleet: &Fleet,
    run_id: &str,
    step_name: &str,
    status: &str,
) -> Result<Value, String> {
    let description = format!("the step {step_name} to be {status}");
    wait_for(CLAIM_LIMIT, &description, || {
        let run = show_run(fleet, run_id)?;
        let step = find_step(&run, step_name);
        let has_status = step.is_some_and(|step| step["status"] == status);
        Ok(has_status.then_some(run))
    })
}

pub fn write_agent_request(
    fleet: &Fleet,
    agent_key: &str,
    file_name: &str,
    request_text: &str,
) -> Result<(), String> {
    let folder = fleet.records_folder().join(agent_key);
    fs::create_dir_all(&folder).map_err(describe)?;
    let writing_path = folder.join(format!("{file_name}{WRITING_SUFFIX}"));
    fs::write(&writing_path, request_text).map_err(describe)?;
    fs::rename(&writing_path, folder.join(file_name)).map_err(describe)
}

pub fn release_agent(fleet: &Fleet, agent_key: &str) -> Result<(), String> {
    write_agent_request(fleet, agent_key, RELEASE_FILE_NAME, "")
}

pub fn ask_agent_to_log(
    fleet: &Fleet,
    agent_key: &str,
    line_text: &str,
) -> Result<(), String> {
    write_agent_request(fleet, agent_key, LOG_REQUEST_FILE_NAME, line_text)
}

pub fn ask_agent_to_probe(
    fleet: &Fleet,
    agent_key: &str,
    request_text: &str,
) -> Result<(), String> {
    write_agent_request(
        fleet,
        agent_key,
        PROBE_REQUEST_FILE_NAME,
        request_text,
    )
}

pub fn ask_agent_to_change(
    fleet: &Fleet,
    agent_key: &str,
    changed_path: &str,
    changed_text: &str,
) -> Result<(), String> {
    let request_text = format!("{changed_path}\n{changed_text}\n");
    write_agent_request(
        fleet,
        agent_key,
        CHANGE_REQUEST_FILE_NAME,
        &request_text,
    )
}

pub fn ask_agent_to_report(
    fleet: &Fleet,
    agent_key: &str,
    result_text: &str,
) -> Result<(), String> {
    write_agent_request(
        fleet,
        agent_key,
        RESULT_REQUEST_FILE_NAME,
        result_text,
    )
}
