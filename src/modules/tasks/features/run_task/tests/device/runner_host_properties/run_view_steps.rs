use std::thread;
use std::time::{Duration, Instant};

use agon_shared::ids::RunId;
use serde_json::{Value, json};

use crate::support::command_builders::create_task_command;
use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::node_runtime_properties::watch_desk::LOCAL_NETWORK_LINK;
use crate::support::runner_bridge_properties::file_host_fixture::FileHost;
use crate::support::waiting::wait_for;

pub const LOST_AT_FIELD: &str = "link_lost_at";
const RUN_LIMIT: Duration = Duration::from_secs(120);
const VIEW_LIMIT: Duration = Duration::from_secs(30);
const VIEW_PAUSE: Duration = Duration::from_millis(200);
const PLAN_DETAILS: &str = "plan the watched change";
const DONE_STATUS: &str = "done";

fn show_run(host: &FileHost, run_id: RunId) -> Result<Value, String> {
    let shown = host.nodes.client.run(&json!({
        "command": "show_run",
        "run_id": run_id.0.to_string(),
    }))?;
    Ok(shown["run"].clone())
}

pub fn finish_new_run(host: &FileHost) -> Result<RunId, String> {
    let client = &host.nodes.client;
    let workspace_id = &host.nodes.workspace_id;
    let task =
        create_task_command(workspace_id, &host.project_id, PLAN_DETAILS);
    let created = client.run(&task)?;
    let started = client.run(&json!({
        "command": "start_task",
        "task_id": read_text(&created, "/id")?,
    }))?;
    let run_text = read_text(&started, "/id")?;
    let run_id: RunId =
        serde_json::from_value(json!(run_text)).map_err(describe)?;
    wait_for(RUN_LIMIT, "the run to finish", || {
        let run = show_run(host, run_id)?;
        Ok((run["status"] == DONE_STATUS).then_some(()))
    })?;
    Ok(run_id)
}

pub fn wait_for_server_link(
    host: &FileHost,
    run_id: RunId,
    expected_link: &str,
) -> Result<Value, String> {
    wait_for(VIEW_LIMIT, "the recorded runner link", || {
        let run = show_run(host, run_id)?;
        Ok((run["link"] == expected_link).then_some(run))
    })
}

pub fn stays_linked(
    host: &FileHost,
    run_id: RunId,
    period: Duration,
) -> Result<bool, String> {
    let deadline = Instant::now() + period;
    while Instant::now() < deadline {
        let run = show_run(host, run_id)?;
        if run["link"] != LOCAL_NETWORK_LINK {
            return Ok(false);
        }
        thread::sleep(VIEW_PAUSE);
    }
    Ok(true)
}
