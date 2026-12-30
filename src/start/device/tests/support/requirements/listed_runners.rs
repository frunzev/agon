use serde_json::{Value, json};

use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::waiting::wait_for;

pub fn list_runners(fleet: &Fleet) -> Result<Vec<Value>, String> {
    let runners = fleet.run(&json!({
        "command": "list_runners",
        "workspace_id": fleet.workspace_id,
    }))?;
    Ok(runners["runners"].as_array().cloned().unwrap_or_default())
}

pub fn is_runner_online(
    fleet: &Fleet,
    device_id: &str,
) -> Result<bool, String> {
    let listed = list_runners(fleet)?;
    Ok(listed.iter().any(|entry| {
        let runner = &entry["runner"];
        runner["device_id"] == device_id && runner["online"] == true
    }))
}

pub fn is_taking_new_runs(
    fleet: &Fleet,
    device_id: &str,
) -> Result<bool, String> {
    let listed = list_runners(fleet)?;
    Ok(listed.iter().any(|entry| {
        let runner = &entry["runner"];
        runner["device_id"] == device_id
            && runner["accepting_new_runs"] == true
    }))
}

pub fn pause_runner(fleet: &Fleet, device_id: &str) -> Result<(), String> {
    wait_for_runner_online(fleet, device_id)?;
    fleet
        .run(&json!({ "command": "pause_runner", "device_id": device_id }))?;
    Ok(())
}

pub fn resume_runner(fleet: &Fleet, device_id: &str) -> Result<(), String> {
    wait_for_runner_online(fleet, device_id)?;
    fleet
        .run(&json!({ "command": "resume_runner", "device_id": device_id }))?;
    Ok(())
}

pub fn wait_for_runner_offline(
    fleet: &Fleet,
    device_id: &str,
) -> Result<(), String> {
    wait_for(CLAIM_LIMIT, "the runner to be offline", || {
        Ok((!is_runner_online(fleet, device_id)?).then_some(()))
    })
}

pub fn wait_for_runner_online(
    fleet: &Fleet,
    device_id: &str,
) -> Result<(), String> {
    wait_for(CLAIM_LIMIT, "the runner to be online", || {
        Ok(is_runner_online(fleet, device_id)?.then_some(()))
    })
}
