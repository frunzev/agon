use std::time::Duration;

use serde_json::{Value, json};

use crate::support::command_builders::{PROJECT_NAME, create_task_command};
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::test_device::TestDevice;
use crate::support::waiting::wait_for;

pub const READ_ONLY_ACCESS: &str = "read_only";
pub const PUSHING_ACCESS: &str = "push_after_approval";
const DEFAULT_BRANCH: &str = "main";

pub fn create_local_project(
    client: &TestDevice,
    workspace_id: &str,
    agent_access: &str,
) -> Result<String, String> {
    let project = client.run(&json!({
        "command": "create_project",
        "workspace_id": workspace_id,
        "name": PROJECT_NAME,
        "repositories": [{
            "address": LOCAL_REPOSITORY_ADDRESS,
            "default_branch": DEFAULT_BRANCH,
            "agent_access": agent_access,
        }],
    }))?;
    read_text(&project, "/id")
}

pub fn start_created_task(
    client: &TestDevice,
    task_command: &Value,
) -> Result<String, String> {
    let created = client.run(task_command)?;
    let run = client.run(&json!({
        "command": "start_task",
        "task_id": read_text(&created, "/id")?,
    }))?;
    read_text(&run, "/id")
}

pub struct StartedTaskRun {
    pub task_id: String,
    pub run_id: String,
}

pub fn create_task_starting_now(
    client: &TestDevice,
    task_command: &Value,
) -> Result<StartedTaskRun, String> {
    let mut starting_task = task_command.clone();
    starting_task["start"] = json!("now");
    let created = client.run(&starting_task)?;
    let task_id = read_text(&created, "/id")?;

    let runs = client.run(&json!({
        "command": "list_runs",
        "task_id": task_id,
    }))?;
    let run_id = read_text(&runs, "/0/id")?;
    Ok(StartedTaskRun { task_id, run_id })
}

pub fn wait_for_done_run(
    client: &TestDevice,
    run_id: &str,
    limit: Duration,
) -> Result<Value, String> {
    wait_for(limit, "the run to finish", || {
        let shown =
            client.run(&json!({ "command": "show_run", "run_id": run_id }))?;
        let is_done = shown["run"]["status"] == "done";
        Ok(is_done.then_some(shown))
    })
}

pub fn refuse_an_ended_run(shown: &Value) -> Result<(), String> {
    let status = &shown["run"]["status"];
    if status == "failed" || status == "cancelled" {
        return Err(format!("the run ended early: {}", shown["run"]));
    }
    Ok(())
}

pub fn read_done_run(shown: Value) -> Result<Option<Value>, String> {
    refuse_an_ended_run(&shown)?;
    let is_done = shown["run"]["status"] == "done";
    Ok(is_done.then_some(shown))
}

pub fn run_planning_task(
    client: &TestDevice,
    workspace_id: &str,
    limit: Duration,
) -> Result<String, String> {
    let project_id =
        create_local_project(client, workspace_id, READ_ONLY_ACCESS)?;
    let task = create_task_command(workspace_id, &project_id, "plan");
    let run_id = start_created_task(client, &task)?;
    wait_for_done_run(client, &run_id, limit)?;
    Ok(project_id)
}
