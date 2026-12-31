use agon_modules::devices::{
    ACCOUNTS, CreateAccountRequest, DeviceRole, StoredState,
};
use agon_modules::workspaces::WorkspaceProofs;
use agon_shared::encryption::KEY_LENGTH;
use agon_shared::ids::WorkspaceId;
use axum::http::{Method, StatusCode};
use chrono::DateTime;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::fixtures::{
    WORKSPACE_NAME, account_request_for, grant_for, identity_from_seed,
    registration_for, sealed_key_for,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    copy_to_backup, start_group, term_for,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on, encode_json,
};

const REFUSAL_CASES: u32 = 6;
const NEW_OWNER_SEEDS: std::ops::Range<u8> = 200..240;
const TAKEOVER_TERM_NUMBER: u64 = 2;
const DEVICE_NAME: &str = "new-laptop";

async fn send_account_request(
    test: &TestServer,
    request: &CreateAccountRequest,
) -> TestResponse {
    test.send_unsigned(Method::POST, ACCOUNTS, encode_json(request))
        .await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_create_account_property_a_copied_account_is_never_replaced(
        new_owner_seed in NEW_OWNER_SEEDS,
    ) {
        let fixture = block_on(start_group());
        let backup = &fixture.backup;
        let unused_code = backup.read_setup_code();
        block_on(copy_to_backup(&fixture)).expect("the backup has a copy");
        let term =
            term_for(&fixture.backup_device, backup, TAKEOVER_TERM_NUMBER);
        backup.server.take_over(&term).expect("the backup takes over");
        let state_before = read_state(backup);

        let new_owner = identity_from_seed(new_owner_seed);
        let workspace_id = WorkspaceId(Uuid::new_v4());
        let request =
            account_request_for(&new_owner, workspace_id, unused_code);
        let response = block_on(send_account_request(backup, &request));

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
        prop_assert_eq!(
            response.error_message(),
            "the account already exists"
        );
        prop_assert_eq!(read_state(backup), state_before);
    }

    #[test]
    fn test_register_device_property_keys_of_another_length_are_refused(
        key_length in 0_usize..=(2 * KEY_LENGTH),
        is_signing_key in any::<bool>(),
    ) {
        prop_assume!(key_length != KEY_LENGTH);
        let test = TestServer::start();
        let owner = identity_from_seed(NEW_OWNER_SEEDS.start);
        let mut device =
            registration_for(&owner, DEVICE_NAME, DeviceRole::Client);
        if is_signing_key {
            device.signing_public_key.resize(key_length, 0);
        } else {
            device.sealing_public_key.resize(key_length, 0);
        }
        let request = CreateAccountRequest {
            grant: grant_for(&owner, &device, DateTime::UNIX_EPOCH),
            device,
            workspace_name: WORKSPACE_NAME.to_owned(),
            sealed_workspace_key: sealed_key_for(WorkspaceId(Uuid::new_v4())),
            setup_code: test.read_setup_code(), workspace_proofs: WorkspaceProofs::default(), };

        let response = block_on(send_account_request(&test, &request));

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "a device key has the wrong length"
        );
        prop_assert_eq!(read_state(&test), StoredState::default());
    }
}
