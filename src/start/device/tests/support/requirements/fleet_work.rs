use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_workflows::{
    WorkflowAgentPlan, WorkflowPlan, all_workspaces, connect_in_order,
    create_task_with_workflow, create_workflow, sign_workflow,
    start_created_task,
};
use crate::support::waiting::wait_for;

pub const CLAIM_LIMIT: Duration = Duration::from_secs(90);
pub const TASK_DETAILS: &str = "Work on the task";
pub const CLAUDE_CODE_KIND: &str = "claude_code";
pub const STEP_ALLOWED_HOST: &str = "localhost";
pub const CHANGE_REQUEST_FILE_NAME: &str = "change-request";
pub const COMMIT_REQUEST_FILE_NAME: &str = "commit-request";
const CHANGE_MARKER_NAME: &str = "changed";
const RELEASE_FILE_NAME: &str = "release";
const LOG_REQUEST_FILE_NAME: &str = "log-request";
const PROBE_REQUEST_FILE_NAME: &str = "probe-request";
const RESULT_REQUEST_FILE_NAME: &str = "result-request";
const WRITING_SUFFIX: &str = ".writing";
const LISTENING_LINE: &str = "listening";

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
    let agent_folder = fleet.records_folder().join(agent_key);
    write_request_file(&agent_folder, file_name, request_text)
}

pub fn write_request_file(
    agent_folder: &Path,
    file_name: &str,
    request_text: &str,
) -> Result<(), String> {
    fs::create_dir_all(agent_folder).map_err(describe)?;
    let writing_name = format!("{file_name}{WRITING_SUFFIX}");
    let writing_path = agent_folder.join(writing_name);
    fs::write(&writing_path, request_text).map_err(describe)?;
    fs::rename(&writing_path, agent_folder.join(file_name)).map_err(describe)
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

pub fn wait_for_listening_agent(
    fleet: &Fleet,
    agent_key: &str,
) -> Result<(), String> {
    ask_agent_to_log(fleet, agent_key, LISTENING_LINE)?;

    let agent_folder = fleet.records_folder().join(agent_key);
    let log_request = agent_folder.join(LOG_REQUEST_FILE_NAME);
    wait_for(CLAIM_LIMIT, "the agent to listen", || {
        Ok((!log_request.exists()).then_some(()))
    })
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

pub fn let_agent_change_file(
    fleet: &Fleet,
    agent_key: &str,
    request_file_name: &str,
    change: (&str, &str),
) -> Result<(), String> {
    let (changed_path, changed_text) = change;
    let request_text = format!("{changed_path}\n{changed_text}\n");
    write_agent_request(fleet, agent_key, request_file_name, &request_text)?;

    let agent_folder = fleet.records_folder().join(agent_key);
    let marker = agent_folder.join(CHANGE_MARKER_NAME);
    wait_for(CLAIM_LIMIT, "the agent to change the file", || {
        Ok(marker.exists().then_some(()))
    })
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
