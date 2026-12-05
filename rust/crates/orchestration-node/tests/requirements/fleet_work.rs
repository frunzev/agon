use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use crate::fleet::Fleet;
use crate::fleet_text::{describe, read_text};
use crate::waiting::wait_for;

pub const CLAIM_LIMIT: Duration = Duration::from_secs(90);
const TASK_DETAILS: &str = "Work on the task";
const RELEASE_FILE_NAME: &str = "release";
const LOG_REQUEST_FILE_NAME: &str = "log-request";
const PROBE_REQUEST_FILE_NAME: &str = "probe-request";
const CHANGE_REQUEST_FILE_NAME: &str = "change-request";
const WRITING_SUFFIX: &str = ".writing";

#[derive(Clone, Debug)]
pub struct PlannedStep {
    pub name: String,
    pub agent_key: String,
}

fn describe_agent(position: usize, step: &PlannedStep) -> Value {
    json!({
        "id": agent_id_for(&step.agent_key),
        "name": step.name,
        "kind": "claude_code",
        "task": step.agent_key,
        "runs_on": { "kind": "any_free_runner" },
        "skills": [],
        "uses_automatic_skills": false,
        "approval_policy": "never_ask",
        "position": { "horizontal": position, "vertical": 0.0 },
    })
}

fn agent_id_for(agent_key: &str) -> String {
    let number: String =
        agent_key.chars().filter(char::is_ascii_digit).collect();
    format!("00000000-0000-0000-0000-{number:0>12}")
}

fn describe_connections(steps: &[PlannedStep]) -> Vec<Value> {
    let mut connections = Vec::new();
    for pair in steps.windows(2) {
        connections.push(json!({
            "from": agent_id_for(&pair[0].agent_key),
            "to": agent_id_for(&pair[1].agent_key),
        }));
    }
    connections
}

pub fn start_workflow_task(
    fleet: &Fleet,
    title: &str,
    steps: &[PlannedStep],
) -> Result<String, String> {
    let task_id = create_workflow_task(fleet, title, TASK_DETAILS, steps)?;
    let run = fleet.run(&json!({
        "command": "start_task",
        "task_id": task_id,
    }))?;
    read_text(&run, "/id")
}

pub fn create_workflow_task(
    fleet: &Fleet,
    title: &str,
    details: &str,
    steps: &[PlannedStep],
) -> Result<String, String> {
    let first_step = steps.first().ok_or("a task needs a step")?;
    let mut agents = Vec::new();
    for (position, step) in steps.iter().enumerate() {
        agents.push(describe_agent(position, step));
    }
    let workflow = fleet.run(&json!({
        "command": "create_workflow",
        "workspace_id": fleet.workspace_id,
        "name": format!("flow-{}", first_step.agent_key),
        "availability": { "kind": "all_workspaces" },
        "agents": agents,
        "connections": describe_connections(steps),
    }))?;
    let workflow_id = read_text(&workflow, "/workflow/id")?;
    fleet.run(&json!({
        "command": "sign_workflow",
        "workflow_id": workflow_id,
    }))?;
    let task = fleet.run(&json!({
        "command": "create_task",
        "start": "later",
        "task": {
            "workspace_id": fleet.workspace_id,
            "project_id": fleet.project_id,
            "title": title,
            "details": details,
            "doer": { "kind": "workflow", "workflow_id": workflow_id },
            "runs_on": { "kind": "any_free_runner" },
            "agent_place": "local_process",
            "skills": [],
            "uses_automatic_skills": false,
            "approval_policy": "never_ask",
        },
    }))?;
    read_text(&task, "/id")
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

fn write_agent_request(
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
