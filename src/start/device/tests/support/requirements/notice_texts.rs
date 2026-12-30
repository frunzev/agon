use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::support::json_text::read_text;

const OUTAGE_ENDINGS: [&str; 2] = [" is offline", " is back online"];
const WAITING_STATUS: &str = "waiting";
const QUEUED_STATUS: &str = "queued";

pub type ClientCall<'call> =
    dyn FnMut(&Value) -> Result<Value, String> + 'call;

fn list_entries(listing: &Value) -> Vec<Value> {
    listing.as_array().cloned().unwrap_or_default()
}

pub fn list_machine_notices(
    ask: &mut ClientCall<'_>,
) -> Result<Vec<String>, String> {
    let audit = ask(&json!({ "command": "list_audit" }))?;
    let mut notices = Vec::new();
    for entry in list_entries(&audit["entries"]) {
        let event = read_text(&entry, "/event")?;
        if OUTAGE_ENDINGS.iter().any(|ending| event.ends_with(ending)) {
            notices.push(event);
        }
    }
    Ok(notices)
}

fn has_online_runner(
    ask: &mut ClientCall<'_>,
    workspace_id: &str,
) -> Result<bool, String> {
    let listing = ask(&json!({
        "command": "list_runners",
        "workspace_id": workspace_id,
    }))?;
    let runners = list_entries(&listing["runners"]);
    Ok(runners
        .iter()
        .any(|entry| entry["runner"]["online"] == true))
}

fn waits_for_runner(run: &Value) -> bool {
    let steps = list_entries(&run["steps"]);
    run["status"] == QUEUED_STATUS
        && steps.iter().any(|step| {
            step["status"] == WAITING_STATUS && step["runner"].is_null()
        })
}

pub fn list_task_notices(
    ask: &mut ClientCall<'_>,
    workspace_id: &str,
) -> Result<Vec<String>, String> {
    let is_any_runner_online = has_online_runner(ask, workspace_id)?;
    let listing = ask(&json!({
        "command": "list_tasks",
        "workspace_id": workspace_id,
    }))?;
    let mut titles = BTreeMap::new();
    let mut notices = Vec::new();
    for view in list_entries(&listing["tasks"]) {
        let title = read_text(&view, "/task/title")?;
        let runs = ask(&json!({
            "command": "list_runs",
            "task_id": view["task"]["id"],
        }))?;
        for run in list_entries(&runs) {
            if waits_for_runner(&run) && !is_any_runner_online {
                notices.push(format!("{title} waits for a runner"));
            }
            titles.insert(read_text(&run, "/id")?, title.clone());
        }
    }

    let person_steps = ask(&json!({ "command": "list_person_steps" }))?;
    for person_step in list_entries(&person_steps) {
        if let Some(title) = titles.get(&read_text(&person_step, "/run_id")?) {
            notices.push(format!("{title} waits for your answer"));
        }
    }
    let approvals = ask(&json!({ "command": "list_approvals" }))?;
    for view in list_entries(&approvals["approvals"]) {
        let run_id = view["approval"]["run_id"].as_str().unwrap_or_default();
        if let (Some(title), true) =
            (titles.get(run_id), view["is_waiting"] == true)
        {
            notices.push(format!("{title} needs your approval"));
        }
    }
    Ok(notices)
}
