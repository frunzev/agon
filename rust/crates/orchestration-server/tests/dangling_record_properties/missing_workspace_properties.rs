use axum::http::StatusCode;
use orchestration_api::catalog::AddWorkspaceDeviceRequest;
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::claim_fixtures::{create_account_with_runner, queue_runs};
use crate::deletion_fixtures::{
    create_workspace, read_last_audit_event, workspace_path,
};
use crate::fixtures::{
    Account, create_project, heartbeat_with, sealed_key_for, send_heartbeat,
};
use crate::pairing_fixtures::{approve_session, join_session};
use crate::saved_state::{read_state, restart_after_change};
use crate::started_pairing::start_runner_pairing;
use crate::test_client::{TestResponse, TestServer, block_on};

const DANGLING_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 4;
const MOST_RUNS: usize = 3;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,10}";
const MISSING_WORKSPACE: &str = "the workspace was not found";

fn lose_workspace(test: &TestServer, workspace_id: WorkspaceId) -> TestServer {
    restart_after_change(test, |state| {
        state.workspaces.remove(&workspace_id);
    })
}

fn is_listed_member(
    test: &TestServer,
    device: &DeviceIdentity,
    workspace_id: WorkspaceId,
) -> bool {
    let state = read_state(test);
    let device = &state.devices[&device.device_id()];
    device.workspaces.contains(&workspace_id)
}

async fn add_member(
    test: &TestServer,
    account: &Account,
    device: &DeviceIdentity,
    workspace_id: WorkspaceId,
) -> TestResponse {
    let request = AddWorkspaceDeviceRequest {
        device_id: device.device_id(),
        sealed_workspace_key: sealed_key_for(workspace_id),
    };
    let path = format!("{}/devices", workspace_path(workspace_id));
    test.post(&account.owner, &path, &request).await
}

async fn start_with_member(
    test: &TestServer,
    workspace_name: &str,
) -> (Account, DeviceIdentity, WorkspaceId) {
    let (account, runner) =
        create_account_with_runner(test, RUNNER_SLOTS).await;
    let workspace_id = create_workspace(test, &account, workspace_name).await;
    let added = add_member(test, &account, &runner, workspace_id).await;
    assert_eq!(added.status, StatusCode::OK, "{added:?}");
    (account, runner, workspace_id)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DANGLING_CASES))]

    #[test]
    fn test_add_workspace_device_property_a_missing_workspace_admits_nobody(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (account, runner, workspace_id) = block_on(async {
            let (account, runner) =
                create_account_with_runner(&test, RUNNER_SLOTS).await;
            let workspace_id = create_workspace(&test, &account, &name).await;
            (account, runner, workspace_id)
        });
        let restarted = lose_workspace(&test, workspace_id);

        let response =
            block_on(add_member(&restarted, &account, &runner, workspace_id));

        prop_assert_eq!(response.status, StatusCode::NOT_FOUND);
        prop_assert_eq!(response.error_message(), MISSING_WORKSPACE);
        prop_assert!(!is_listed_member(&restarted, &runner, workspace_id));
    }

    #[test]
    fn test_add_workspace_device_property_a_member_is_never_added_twice(
        name in NAME_PATTERN,
        attempt_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let (account, runner, workspace_id) =
            block_on(start_with_member(&test, &name));
        let state_before = test.server.snapshot_state()?;

        for _attempt in 0..attempt_count {
            let response =
                block_on(add_member(&test, &account, &runner, workspace_id));

            prop_assert_eq!(response.status, StatusCode::CONFLICT);
        }

        let state_after = test.server.snapshot_state()?;
        prop_assert_eq!(state_after.devices, state_before.devices);
        prop_assert_eq!(
            state_after.workspace_keys,
            state_before.workspace_keys
        );
    }

    #[test]
    fn test_remove_workspace_device_property_a_missing_workspace_is_left(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (account, runner, workspace_id) =
            block_on(start_with_member(&test, &name));
        let restarted = lose_workspace(&test, workspace_id);

        let runner_id = runner.device_id().0;
        let path =
            format!("{}/devices/{runner_id}", workspace_path(workspace_id));
        let removed = block_on(restarted.delete(&account.owner, &path));
        let event = block_on(read_last_audit_event(&restarted, &account));

        prop_assert_eq!(removed.status, StatusCode::NO_CONTENT);
        prop_assert!(!is_listed_member(&restarted, &runner, workspace_id));
        prop_assert_eq!(
            event,
            format!("Removed runner-0 from workspace {}", workspace_id.0)
        );
    }

    #[test]
    fn test_withdraw_workspace_property_a_member_without_keys_is_removed(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (account, runner, workspace_id) =
            block_on(start_with_member(&test, &name));
        let runner_id = runner.device_id();
        let restarted = restart_after_change(&test, |state| {
            state.workspace_keys.remove(&runner_id);
        });

        let path = format!(
            "{}/devices/{}",
            workspace_path(workspace_id),
            runner_id.0
        );
        let removed = block_on(restarted.delete(&account.owner, &path));

        prop_assert_eq!(removed.status, StatusCode::NO_CONTENT);
        prop_assert!(!is_listed_member(&restarted, &runner, workspace_id));
        let state = restarted.server.snapshot_state()?;
        prop_assert!(!state.workspace_keys.contains_key(&runner_id));
    }

    #[test]
    fn test_approve_pairing_property_a_missing_workspace_pairs_nobody(
        attempt_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let started = block_on(start_runner_pairing(&test));
        let account = &started.account;
        let code = &started.session.code;
        let registration = &started.registration;
        block_on(join_session(&test, code, registration.clone()));
        let restarted = lose_workspace(&test, account.workspace_id);

        for _attempt in 0..attempt_count {
            let approved = block_on(approve_session(
                &restarted, account, code, registration,
            ));

            prop_assert_eq!(approved.status, StatusCode::NOT_FOUND);
            prop_assert_eq!(approved.error_message(), MISSING_WORKSPACE);
        }
        let state = restarted.server.snapshot_state()?;
        prop_assert_eq!(state.devices.len(), 1);
    }

    #[test]
    fn test_claim_next_run_property_a_missing_workspace_gives_no_run(
        run_count in 1..=MOST_RUNS,
    ) {
        let test = TestServer::start();
        let (account, runner) = block_on(async {
            let (account, runner) =
                create_account_with_runner(&test, RUNNER_SLOTS).await;
            let project = create_project(&test, &account).await;
            let target = RunnerTarget::AnyFreeRunner;
            queue_runs(&test, &account, project.id, &target, run_count).await;
            (account, runner)
        });
        let restarted = lose_workspace(&test, account.workspace_id);

        let claimed = block_on(async {
            let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
            send_heartbeat(&restarted, &runner, &heartbeat).await;
            restarted.post_empty(&runner, "/runners/claim").await
        });

        prop_assert_eq!(claimed.status, StatusCode::NOT_FOUND);
        prop_assert_eq!(claimed.error_message(), MISSING_WORKSPACE);
        let state = restarted.server.snapshot_state()?;
        for record in state.runs.values() {
            prop_assert_eq!(&record.run.steps[0].runner, &None);
        }
    }
}
