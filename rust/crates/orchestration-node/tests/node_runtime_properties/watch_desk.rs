use std::sync::Arc;
use std::time::Duration;

use orchestration_api::work::{RunAssignment, RunEvent, RunEventsRequest};
use orchestration_core::run::StepStatus;
use orchestration_node::runner_bridge::NodeRunnerServer;
use orchestration_runner::runner_server::RunnerServer;
use serde_json::{Value, json};
use tokio::runtime::Runtime;

use crate::node_runtime_properties::fake_runner::{FakeRunner, RunnerAnswer};
use crate::node_runtime_properties::peer_publishing::{
    publish_address_for, wait_for_announcement,
};
use crate::node_runtime_properties::separate_runner::{
    SeparateRunner, pair_separate_runner,
};
use crate::support::command_builders::{PreparedWorkspace, prepare_workspace};
use crate::support::runner_access::{
    ClaimedRun, claim_next_assignment, claim_task_with, open_runner,
    started_task_command, test_runtime,
};
use crate::support::test_device::{
    StoppedDevice, TestDevice, describe, read_text,
};

pub const NO_ACTIVE_RUNNER: &str =
    "no runner is working on this run right now";
pub const LOCAL_NETWORK_LINK: &str = "local_network";
pub const UNREACHABLE_LINK: &str = "unreachable";
pub const REST_END_LIMIT: Duration = Duration::from_secs(20);
const WATCHED_DETAILS: &str = "Watch the fake runner";

#[derive(Debug)]
pub struct WatchDesk {
    pub claimed: ClaimedRun,
    pub fake_runner: FakeRunner,
    _runner_device: StoppedDevice,
}

#[derive(Debug)]
pub struct UnclaimedDesk {
    pub prepared: PreparedWorkspace,
    pub fake_runner: FakeRunner,
    pub run_id: String,
}

#[derive(Debug)]
pub struct OwnRunDesk {
    pub prepared: PreparedWorkspace,
    pub run_id: String,
    runner: Arc<NodeRunnerServer>,
    runtime: Runtime,
}

#[derive(Debug)]
struct FakeRunnerDesk {
    prepared: PreparedWorkspace,
    separate_runner: SeparateRunner,
    fake_runner: FakeRunner,
}

fn prepare_with_fake_runner(
    answer: RunnerAnswer,
) -> Result<FakeRunnerDesk, String> {
    let prepared = prepare_workspace()?;
    let separate_runner = pair_separate_runner(&prepared)?;
    let client_address = wait_for_announcement(&prepared.device)?;
    let fake_runner = FakeRunner::start(answer, client_address)?;
    publish_address_for(
        &prepared.server.address,
        &separate_runner.identity,
        &fake_runner.address,
    )?;
    Ok(FakeRunnerDesk {
        prepared,
        separate_runner,
        fake_runner,
    })
}

pub fn open_watch_desk(answer: RunnerAnswer) -> Result<WatchDesk, String> {
    let FakeRunnerDesk {
        prepared,
        separate_runner,
        fake_runner,
    } = prepare_with_fake_runner(answer)?;
    let task_command = started_task_command(&prepared, WATCHED_DETAILS);
    let claimed =
        claim_task_with(separate_runner.server, prepared, &task_command)?;
    let desk = WatchDesk {
        claimed,
        fake_runner,
        _runner_device: separate_runner.device,
    };
    change_claimed_step(&desk, StepStatus::Running)?;
    Ok(desk)
}

pub fn open_unclaimed_desk(
    answer: RunnerAnswer,
) -> Result<UnclaimedDesk, String> {
    let FakeRunnerDesk {
        prepared,
        fake_runner,
        ..
    } = prepare_with_fake_runner(answer)?;
    let run_id = start_watched_task(&prepared)?;
    Ok(UnclaimedDesk {
        prepared,
        fake_runner,
        run_id,
    })
}

pub fn open_own_run_desk() -> Result<OwnRunDesk, String> {
    let prepared = prepare_workspace()?;
    wait_for_announcement(&prepared.device)?;
    let run_id = start_watched_task(&prepared)?;
    let runner = open_runner(&prepared)?;
    Ok(OwnRunDesk {
        prepared,
        run_id,
        runner,
        runtime: test_runtime()?,
    })
}

fn start_watched_task(prepared: &PreparedWorkspace) -> Result<String, String> {
    let task_command = started_task_command(prepared, WATCHED_DETAILS);
    let task = prepared.device.run(&task_command)?;
    let task_id = read_text(&task, "/id")?;
    let runs = prepared
        .device
        .run(&json!({ "command": "list_runs", "task_id": task_id }))?;
    read_text(&runs, "/0/id")
}

pub fn claim_own_run(
    desk: &OwnRunDesk,
    status: StepStatus,
) -> Result<(), String> {
    let assignment = claim_next_assignment(&desk.runner, &desk.runtime)?;
    post_step_status(&desk.runner, &desk.runtime, &assignment, status)
}

pub fn watch_run(device: &TestDevice, run_id: &str) -> Result<Value, String> {
    device.run(&json!({ "command": "watch_run", "run_id": run_id }))
}

pub fn watch_claimed_run(desk: &WatchDesk) -> Result<Value, String> {
    let run_id = desk.claimed.assignment.run.id.0.to_string();
    watch_run(&desk.claimed.prepared.device, &run_id)
}

pub fn post_step_status(
    runner: &NodeRunnerServer,
    runtime: &Runtime,
    assignment: &RunAssignment,
    status: StepStatus,
) -> Result<(), String> {
    let request = RunEventsRequest {
        batch_id: None,
        events: vec![RunEvent::StepStatusChanged {
            step_name: assignment.step_name.clone(),
            status,
        }],
    };
    let posting = runner.post_run_events(assignment.run.id, &request);
    runtime.block_on(posting).map_err(describe)
}

pub fn change_claimed_step(
    desk: &WatchDesk,
    status: StepStatus,
) -> Result<(), String> {
    let claimed = &desk.claimed;
    post_step_status(
        &claimed.runner,
        &claimed.runtime,
        &claimed.assignment,
        status,
    )
}

pub fn read_watch_problem(view: &Value) -> String {
    view["problem"].as_str().unwrap_or_default().to_owned()
}
