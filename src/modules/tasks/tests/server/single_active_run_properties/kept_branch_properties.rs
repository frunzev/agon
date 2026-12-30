use agon_modules::devices::DeviceRole;
use agon_modules::tasks::{Run, RunEvent};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;

use crate::server::single_active_run_properties::active_run_desk::{
    ActiveRunDesk, WorkKind, open_desk, work_kind_strategy,
};
use crate::support::server_properties::fixtures::{
    heartbeat_with, identity_from_seed, pair_device, send_heartbeat,
};
use crate::support::server_properties::run_fixtures::{claim_by, post_events};
use crate::support::server_properties::test_client::block_on;

const KEPT_BRANCH_CASES: u32 = 6;
const RUNNER_SEED: u8 = 60;
const RUNNER_NAME: &str = "office-server";
const MOST_RUNS: u32 = 3;

async fn pair_ready_runner(desk: &ActiveRunDesk) -> DeviceIdentity {
    let runner = identity_from_seed(RUNNER_SEED);
    let role = DeviceRole::Runner;
    pair_device(&desk.test, &desk.account, &runner, RUNNER_NAME, role).await;
    let heartbeat = heartbeat_with(&[], MOST_RUNS, 0);
    send_heartbeat(&desk.test, &runner, &heartbeat).await;
    runner
}

async fn finish_run_in(
    desk: &ActiveRunDesk,
    runner: &DeviceIdentity,
    branch: Option<&String>,
) {
    let run = claim_by(&desk.test, runner).await.expect("a run waits");
    let mut events = Vec::new();
    if let Some(branch) = branch {
        let branch = branch.clone();
        events.push(RunEvent::WorktreeCreated { branch });
    }
    events.push(RunEvent::Finished);
    let (status, _run) = post_events(&desk.test, runner, &run, events).await;
    assert_eq!(status, StatusCode::OK);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEPT_BRANCH_CASES))]

    #[test]
    fn test_find_kept_branch_property_a_new_run_goes_on_in_the_last_branch(
        branches in vec(option::of("task/[a-z]{1,8}"), 1..=MOST_RUNS as usize),
        kind in work_kind_strategy(),
    ) {
        let desk = open_desk(kind.schedule());
        let newest_run: Run = block_on(async {
            let runner = pair_ready_runner(&desk).await;
            for branch in &branches {
                desk.save_and_start().await;
                finish_run_in(&desk, &runner, branch.as_ref()).await;
            }
            desk.start().await.json()
        });

        let last_branch = branches.into_iter().flatten().next_back();
        let expected_branch = match kind {
            WorkKind::Task => last_branch,
            WorkKind::Job => None,
        };
        prop_assert_eq!(newest_run.worktree_branch, expected_branch);
    }
}
