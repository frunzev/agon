use std::path::PathBuf;

use agon_modules::devices::{LinkPoint, PeerAddress, RunnerLink};
use agon_modules::tasks::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
};
use agon_shared::ids::RunId;
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::{
    wait_for_any_start, wait_for_start_under,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    PlannedStep, start_workflow_task, wait_for_step_running_on,
};
use crate::support::requirements::link_endpoints::LINK_LIMIT;
use crate::support::requirements::link_world::ConnectionOutcome;

const WATCHED_STEP: &str = "work";
const WATCHED_AGENT_KEY: &str = "agent-key-1";
const UNREACHABLE_LINK: &str = "unreachable";
const NO_REASON: &str = "the watch ended without a reason";

#[derive(Clone, Debug)]
pub struct WatchedRun {
    pub title: String,
    pub run_id: String,
    pub runner_name: String,
    pub step: PlannedStep,
}

impl WatchedRun {
    pub fn read_run_id(&self) -> Result<RunId, String> {
        let run_id = Value::String(self.run_id.clone());
        serde_json::from_value(run_id).map_err(describe)
    }

    pub fn wait_until_started(&self, fleet: &Fleet) -> Result<(), String> {
        let agent_key = &self.step.agent_key;
        wait_for_any_start(fleet.records_folder(), agent_key)?;
        Ok(())
    }

    pub fn wait_for_task_folder(
        &self,
        fleet: &Fleet,
    ) -> Result<PathBuf, String> {
        let runner_data = fleet.runner_data_folder(&self.runner_name)?;
        let agent_key = &self.step.agent_key;
        let records = fleet.records_folder();
        let start = wait_for_start_under(records, agent_key, &runner_data)?;
        start.folder.canonicalize().map_err(describe)
    }

    pub fn watch_command(&self) -> Value {
        json!({ "command": "watch_run", "run_id": self.run_id })
    }
}

pub fn plan_watched_step() -> PlannedStep {
    PlannedStep {
        name: WATCHED_STEP.to_owned(),
        agent_key: WATCHED_AGENT_KEY.to_owned(),
    }
}

pub fn start_run_on(
    fleet: &mut Fleet,
    runner_name: &str,
    title: &str,
    step: PlannedStep,
) -> Result<WatchedRun, String> {
    fleet.pair_runner(runner_name)?;
    let run_id =
        start_workflow_task(fleet, title, std::slice::from_ref(&step))?;
    let device_id = fleet.runner(runner_name)?.device_id.clone();
    wait_for_step_running_on(fleet, &run_id, &step.name, &device_id)?;
    Ok(WatchedRun {
        title: title.to_owned(),
        run_id,
        runner_name: runner_name.to_owned(),
        step,
    })
}

pub fn find_listed_device(
    fleet: &Fleet,
    field: &str,
    wanted: &str,
) -> Result<Option<Value>, String> {
    let devices = fleet.run(&json!({ "command": "list_devices" }))?;
    let listed = devices.as_array().cloned().unwrap_or_default();
    let mut listed_devices =
        listed.iter().map(|entry| entry["device"].clone());
    Ok(listed_devices.find(|device| device[field] == wanted))
}

pub fn find_runner_address(
    fleet: &Fleet,
    device_id: &str,
) -> Result<PeerAddress, String> {
    let device = find_listed_device(fleet, "id", device_id)?
        .ok_or("the runner is not listed")?;
    let address: Value = device["peer_address"]["address"].clone();
    serde_json::from_value(address).map_err(describe)
}

pub fn find_device_id(fleet: &Fleet, name: &str) -> Result<String, String> {
    let device = find_listed_device(fleet, "name", name)?
        .ok_or_else(|| format!("{name} is not listed"))?;
    let device_id = device["id"].as_str();
    let device_id = device_id.ok_or_else(|| format!("{name} has no id"))?;
    Ok(device_id.to_owned())
}

pub async fn ask_to_watch(
    link_point: &LinkPoint,
    runner_address: &PeerAddress,
    run_id: RunId,
) -> Result<(RunnerMessage, RunnerLink), String> {
    let calling = link_point.call_device(runner_address).await;
    let mut link = calling.map_err(describe)?;
    let watch = ClientMessage::Watch { run_id };
    let frame = encode_link_message(&watch).map_err(describe)?;
    link.sender.send_frame(&frame).await.map_err(describe)?;
    let receiving = timeout(LINK_LIMIT, link.receiver.receive_frame());
    let received = receiving.await.map_err(describe)?;
    let reply = received.map_err(describe)?.ok_or("the link closed")?;
    let message: RunnerMessage =
        decode_link_message(&reply).map_err(describe)?;
    Ok((message, link.sender.link_kind()))
}

pub fn read_runner_reply(
    outcome: Result<(RunnerMessage, RunnerLink), String>,
) -> ConnectionOutcome {
    match outcome {
        Ok((RunnerMessage::Accepted, link_kind)) => {
            ConnectionOutcome::Linked(link_kind)
        }
        Ok((reply, _link_kind)) => {
            ConnectionOutcome::Refused(format!("{reply:?}"))
        }
        Err(problem) => ConnectionOutcome::Refused(problem),
    }
}

#[derive(Debug)]
pub enum WatchOutcome {
    Linked,
    Refused(String),
}

pub fn read_watch_view(reply: Result<Value, String>) -> WatchOutcome {
    let view = match reply {
        Ok(view) => view,
        Err(refusal) => return WatchOutcome::Refused(refusal),
    };
    if view["link"] != UNREACHABLE_LINK {
        return WatchOutcome::Linked;
    }
    let reason = view["problem"].as_str().unwrap_or(NO_REASON);
    WatchOutcome::Refused(reason.to_owned())
}
