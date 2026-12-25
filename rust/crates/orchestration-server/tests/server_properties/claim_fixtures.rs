use axum::http::StatusCode;
use chrono::TimeDelta;
use orchestration_api::work::{ClaimResponse, RunAssignment, TaskStart};
use orchestration_core::device::{DeviceRole, RunnerTarget};
use orchestration_core::identifiers::ProjectId;
use orchestration_security::identity::DeviceIdentity;
use orchestration_server::RUNNER_PRESENCE_TIMEOUT;

use crate::fixtures::{
    Account, create_account, create_project, heartbeat_with,
    identity_from_seed, one_agent_task, pair_device, save_task,
    send_heartbeat, workspace_task,
};
use crate::test_client::TestServer;

pub const FIRST_RUNNER_SEED: u8 = 20;
const SILENT_RUNNER_SLOTS: u32 = 1;

pub async fn claim(
    test: &TestServer,
    runner: &DeviceIdentity,
) -> ClaimResponse {
    let response = test.post_empty(runner, "/runners/claim").await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

pub async fn pair_runners(
    test: &TestServer,
    account: &Account,
    runner_count: u8,
    slots_total: u32,
) -> Vec<DeviceIdentity> {
    let mut runners = Vec::new();
    for position in 0..runner_count {
        let identity = identity_from_seed(FIRST_RUNNER_SEED + position);
        let name = format!("runner-{position}");
        pair_device(test, account, &identity, &name, DeviceRole::Runner).await;
        let heartbeat = heartbeat_with(&[], slots_total, 0);
        send_heartbeat(test, &identity, &heartbeat).await;
        runners.push(identity);
    }
    runners
}

pub async fn create_account_with_runner(
    test: &TestServer,
    slots_total: u32,
) -> (Account, DeviceIdentity) {
    let account = create_account(test).await;
    let mut runners = pair_runners(test, &account, 1, slots_total).await;
    (account, runners.remove(0))
}

pub async fn create_silent_runner(
    test: &TestServer,
    extra_seconds: i64,
) -> DeviceIdentity {
    let (_account, runner) =
        create_account_with_runner(test, SILENT_RUNNER_SLOTS).await;
    let silence = RUNNER_PRESENCE_TIMEOUT + TimeDelta::seconds(extra_seconds);
    test.clock.advance(silence);
    runner
}

pub async fn queue_runs(
    test: &TestServer,
    account: &Account,
    project_id: ProjectId,
    runs_on: &RunnerTarget,
    run_count: usize,
) {
    for _position in 0..run_count {
        let task = one_agent_task(project_id, runs_on.clone(), None);
        save_task(test, account, task, TaskStart::Now).await;
    }
}

pub async fn hold_runs(
    test: &TestServer,
    slots_total: u32,
    run_count: usize,
) -> (Account, DeviceIdentity) {
    let (account, runner) =
        create_account_with_runner(test, slots_total).await;
    let project = create_project(test, &account).await;
    let target = RunnerTarget::AnyFreeRunner;
    queue_runs(test, &account, project.id, &target, run_count).await;
    for _position in 0..run_count {
        let claimed = claim(test, &runner).await;
        assert!(claimed.assignment.is_some());
    }
    (account, runner)
}

pub async fn claim_workspace_task(
    test: &TestServer,
    account: &Account,
    runner: &DeviceIdentity,
) -> RunAssignment {
    let task = workspace_task(account.workspace_id);
    save_task(test, account, task, TaskStart::Now).await;
    claim(test, runner)
        .await
        .assignment
        .expect("the runner gets the run")
}
