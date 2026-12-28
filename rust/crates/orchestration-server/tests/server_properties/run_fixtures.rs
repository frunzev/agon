use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use orchestration_api::work::{
    ClaimRequest, ClaimResponse, RunEvent, RunEventsRequest, TaskStart,
};
use orchestration_core::device::{DeviceRole, RunnerTarget};
use orchestration_core::identifiers::RunId;
use orchestration_core::run::{LogLine, Run};
use orchestration_security::identity::DeviceIdentity;
use orchestration_server::requeue_abandoned_steps;

use crate::fixtures::{
    Account, SEALED_DETAILS, create_account, create_project, heartbeat_with,
    identity_from_seed, one_agent_task, pair_device, save_task,
    send_heartbeat,
};
use crate::test_client::TestServer;

const FIRST_RUNNER_SEED: u8 = 40;
const SECOND_RUNNER_SEED: u8 = 41;

#[derive(Debug)]
pub struct ClaimedRun {
    pub account: Account,
    pub holder: DeviceIdentity,
    pub other: DeviceIdentity,
    pub run: Run,
}

pub async fn claim_by(
    test: &TestServer,
    runner: &DeviceIdentity,
) -> Option<Run> {
    let claim = ClaimRequest::default();
    let response: ClaimResponse =
        test.post(runner, "/runners/claim", &claim).await.json();
    response.assignment.map(|assignment| assignment.run)
}

pub async fn requeue_then_claim_by_other(
    test: &TestServer,
    claimed: &ClaimedRun,
) -> (usize, Option<RunId>) {
    let released_count = requeue_abandoned_steps(&test.server, test.now())
        .expect("the requeue pass works");
    let next_run = claim_by(test, &claimed.other).await;
    (released_count, next_run.map(|run| run.id))
}

pub async fn start_claimed_run(test: &TestServer) -> ClaimedRun {
    start_run_claimed_by(test, DeviceRole::Runner).await
}

pub async fn start_run_claimed_by(
    test: &TestServer,
    role: DeviceRole,
) -> ClaimedRun {
    let account = create_account(test).await;
    let project = create_project(test, &account).await;
    let first = identity_from_seed(FIRST_RUNNER_SEED);
    let second = identity_from_seed(SECOND_RUNNER_SEED);
    for (identity, name) in
        [(&first, "office-server"), (&second, "mac-studio")]
    {
        pair_device(test, &account, identity, name, role).await;
        send_heartbeat(test, identity, &heartbeat_with(&[], 2, 0)).await;
    }
    let task = one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None);
    save_task(test, &account, task, TaskStart::Now).await;
    claim_by_either(test, account, first, second).await
}

pub async fn claim_by_either(
    test: &TestServer,
    account: Account,
    first: DeviceIdentity,
    second: DeviceIdentity,
) -> ClaimedRun {
    if let Some(run) = claim_by(test, &first).await {
        return ClaimedRun {
            account,
            holder: first,
            other: second,
            run,
        };
    }
    let run = claim_by(test, &second)
        .await
        .expect("one of the runners gets the run");
    ClaimedRun {
        account,
        holder: second,
        other: first,
        run,
    }
}

pub fn numbered_log_events(
    at: DateTime<Utc>,
    step_name: &str,
    line_count: usize,
) -> Vec<RunEvent> {
    let mut events = Vec::new();
    for position in 0..line_count {
        events.push(RunEvent::LogAppended {
            line: LogLine {
                at,
                step_name: step_name.to_owned(),
                text: format!("{SEALED_DETAILS}{position}"),
                is_error: false,
                tool_call: None,
                tool_output: None,
            },
        });
    }
    events
}

fn events_path(run: &Run) -> String {
    format!("/runs/{}/events", run.id.0)
}

pub fn run_path(run: &Run) -> String {
    format!("/runs/{}", run.id.0)
}

pub async fn post_events(
    test: &TestServer,
    runner: &DeviceIdentity,
    run: &Run,
    events: Vec<RunEvent>,
) -> (StatusCode, Option<Run>) {
    let batch = RunEventsRequest {
        batch_id: None,
        events,
    };
    post_batch(test, runner, run, &batch).await
}

pub async fn post_batch(
    test: &TestServer,
    runner: &DeviceIdentity,
    run: &Run,
    batch: &RunEventsRequest,
) -> (StatusCode, Option<Run>) {
    let response = test.post(runner, &events_path(run), batch).await;
    let updated_run =
        (response.status == StatusCode::OK).then(|| response.json());
    (response.status, updated_run)
}
