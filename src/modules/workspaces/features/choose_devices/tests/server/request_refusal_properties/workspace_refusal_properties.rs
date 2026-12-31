use agon_modules::agents::Skill;
use agon_modules::devices::{ACCOUNTS, AccountView};
use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, CreateWorkspaceRequest, SealedWorkspaceKey,
    WORKSPACES, WorkspaceProofs,
};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::create_account_with_runner;
use crate::support::server_properties::deletion_fixtures::{
    create_workspace, workspace_path,
};
use crate::support::server_properties::fixtures::{
    create_account, read_workspace, sealed_key_for,
};
use crate::support::server_properties::requeue_fixtures::revoke_runner;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const REFUSAL_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 1;
const WORKSPACE_NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,10}";
const LONGEST_SEALED_KEY: usize = 16;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_create_workspace_property_a_taken_id_keeps_its_workspace(
        name in WORKSPACE_NAME_PATTERN,
        sealed_key in vec(any::<u8>(), 0..LONGEST_SEALED_KEY),
    ) {
        let test = TestServer::start();
        let (status, before, after) = block_on(async {
            let account = create_account(&test).await;
            let before: AccountView =
                test.get(&account.owner, ACCOUNTS).await.json();
            let stored = read_workspace(&test, &account).await;
            let request = CreateWorkspaceRequest {
                name,
                sealed_workspace_key: SealedWorkspaceKey {
                    sealed_key,
                    ..sealed_key_for(stored.id)
                },
                shared_skills: Vec::<Skill>::new(), proofs: WorkspaceProofs::default(), };
            let response =
                test.post(&account.owner, WORKSPACES, &request).await;
            let after: AccountView =
                test.get(&account.owner, ACCOUNTS).await.json();
            (response.status, before, after)
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_add_workspace_device_property_a_revoked_device_gets_no_key(
        name in WORKSPACE_NAME_PATTERN,
        sealed_key in vec(any::<u8>(), 0..LONGEST_SEALED_KEY),
    ) {
        let test = TestServer::start();
        let (response, state, workspace_id, runner_id) = block_on(async {
            let (account, runner) =
                create_account_with_runner(&test, RUNNER_SLOTS).await;
            let workspace_id = create_workspace(&test, &account, &name).await;
            let revoked = revoke_runner(&test, &account, &runner).await;
            assert_eq!(revoked, StatusCode::OK);
            let request = AddWorkspaceDeviceRequest {
                device_id: runner.device_id(),
                sealed_workspace_key: SealedWorkspaceKey {
                    sealed_key,
                    ..sealed_key_for(workspace_id)
                },
            };
            let path = format!("{}/devices", workspace_path(workspace_id));
            let response = test.post(&account.owner, &path, &request).await;
            let state = read_state(&test);
            (response, state, workspace_id, runner.device_id())
        });

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
        prop_assert_eq!(response.error_message(), "the device is revoked");
        let new_key = state.workspace_book.find_key(&runner_id, workspace_id);
        prop_assert!(new_key.is_none());
    }
}
