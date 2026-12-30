use agon_modules::devices::{DeviceKind, DeviceRole, ServerGroupView};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;

use crate::support::server_properties::device_role_fixtures::{
    backup_path, create_account_with_second, device_kind, device_role,
    read_state,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed,
};
use crate::support::server_properties::server_group_fixtures::found_group_on;
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const SECOND_SEED: u8 = 71;

async fn request_backup(
    test: &TestServer,
    caller: &DeviceIdentity,
    device_id: &DeviceId,
) -> TestResponse {
    let path = backup_path(device_id);
    test.send_signed(caller, Method::PUT, &path, Vec::new())
        .await
}

async fn withdraw_backup(
    test: &TestServer,
    caller: &DeviceIdentity,
    device_id: &DeviceId,
) -> TestResponse {
    let path = backup_path(device_id);
    test.send_signed(caller, Method::DELETE, &path, Vec::new())
        .await
}

async fn create_client_with_second(
    test: &TestServer,
    second: &DeviceIdentity,
) -> Account {
    let role = DeviceRole::Client;
    let kind = DeviceKind::Computer;
    create_account_with_second(test, second, role, kind).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_request_backup_property_only_client_computers_are_asked(
        role in device_role(),
        kind in device_kind(),
    ) {
        let test = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let second_id = second.device_id();
        let (asked, revision, repeated) = block_on(async {
            let account =
                create_account_with_second(&test, &second, role, kind).await;
            let owner = &account.owner;
            let asked = request_backup(&test, owner, &second_id).await;
            let revision = read_state(&test).revision;
            let repeated = request_backup(&test, owner, &second_id).await;
            (asked, revision, repeated)
        });

        let can_keep =
            kind == DeviceKind::Computer && role != DeviceRole::Runner;
        let expected = if can_keep {
            StatusCode::OK
        } else {
            StatusCode::FORBIDDEN
        };
        prop_assert_eq!(asked.status, expected);
        prop_assert_eq!(repeated.status, expected);
        let after = read_state(&test);
        prop_assert_eq!(after.revision, revision);
        prop_assert_eq!(
            after.requested_backups.contains(&second_id),
            can_keep
        );
        if can_keep {
            let view: ServerGroupView = asked.json();
            prop_assert_eq!(view.requested_backups, after.requested_backups);
        }
    }

    #[test]
    fn test_request_backup_property_a_phone_is_never_asked(
        role in Just(DeviceRole::Client),
    ) {
        let test = TestServer::start();
        let phone = identity_from_seed(SECOND_SEED);
        let phone_id = phone.device_id();
        let asked = block_on(async {
            let kind = DeviceKind::Phone;
            let account =
                create_account_with_second(&test, &phone, role, kind).await;
            request_backup(&test, &account.owner, &phone_id).await
        });

        prop_assert_eq!(asked.status, StatusCode::FORBIDDEN);
        prop_assert!(read_state(&test).requested_backups.is_empty());
    }

    #[test]
    fn test_request_backup_property_needs_a_group_and_a_known_device(
        unknown_name in "[a-z0-9]{1,20}",
    ) {
        let test = TestServer::start();
        let (without_group, unknown) = block_on(async {
            let account = create_account(&test).await;
            let owner = &account.owner;
            let without_group =
                request_backup(&test, owner, &owner.device_id()).await;
            found_group_on(&test, &account);
            let unknown_id = DeviceId(unknown_name);
            let unknown = request_backup(&test, owner, &unknown_id).await;
            (without_group, unknown)
        });

        prop_assert_eq!(without_group.status, StatusCode::CONFLICT);
        prop_assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        prop_assert!(read_state(&test).requested_backups.is_empty());
    }

    #[test]
    fn test_withdraw_backup_property_undoes_the_request(
        request_count in 1_usize..3,
    ) {
        let test = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let second_id = second.device_id();
        let (group_before, withdrawn, repeated) = block_on(async {
            let account = create_client_with_second(&test, &second).await;
            let group_before = read_state(&test).server_group;
            let owner = &account.owner;
            for _ in 0..request_count {
                request_backup(&test, owner, &second_id).await;
            }
            let withdrawn = withdraw_backup(&test, owner, &second_id).await;
            let repeated = withdraw_backup(&test, owner, &second_id).await;
            (group_before, withdrawn, repeated)
        });

        prop_assert_eq!(withdrawn.status, StatusCode::OK);
        prop_assert_eq!(repeated.status, StatusCode::NOT_FOUND);
        let after = read_state(&test);
        prop_assert!(after.requested_backups.is_empty());
        prop_assert_eq!(after.server_group, group_before);
    }
}
