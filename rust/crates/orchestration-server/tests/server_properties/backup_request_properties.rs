use axum::http::{Method, StatusCode};
use orchestration_api::server_group::ServerGroupView;
use orchestration_core::device::{DeviceKind, DeviceRole};
use orchestration_core::identifiers::DeviceId;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::device_role_fixtures::{
    backup_path, create_account_with_second, device_kind, device_role,
    read_state,
};
use crate::fixtures::{Account, create_account, identity_from_seed};
use crate::server_group_fixtures::{
    BACKUP_ENDPOINT_FILL, found_group_on, join_group, member_for, start_group,
};
use crate::test_client::{TestResponse, TestServer, block_on};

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
    #![proptest_config(ProptestConfig::with_cases(8))]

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
    fn test_request_backup_property_a_member_is_not_asked_again(
        request_count in 1_usize..4,
    ) {
        let (before, after) = block_on(async {
            let fixture = start_group().await;
            let before = read_state(&fixture.active);
            let device_id = fixture.backup_device.device_id();
            for _ in 0..request_count {
                let owner = &fixture.account.owner;
                let asked =
                    request_backup(&fixture.active, owner, &device_id).await;
                assert_eq!(asked.status, StatusCode::OK, "{asked:?}");
            }
            (before, read_state(&fixture.active))
        });

        prop_assert_eq!(after, before);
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

    #[test]
    fn test_withdraw_backup_property_only_the_active_server_must_stay(
        names_the_active_device in any::<bool>(),
    ) {
        let (response, kept_devices, owner_id, backup_id) =
            block_on(async {
                let fixture = start_group().await;
                let owner = &fixture.account.owner;
                let backup_id = fixture.backup_device.device_id();
                let withdrawn_id = if names_the_active_device {
                    owner.device_id()
                } else {
                    backup_id.clone()
                };
                let response =
                    withdraw_backup(&fixture.active, owner, &withdrawn_id)
                        .await;
                let mut kept_devices = Vec::new();
                for member in read_state(&fixture.active).server_group.members
                {
                    kept_devices.push(member.membership.device_id);
                }
                (response, kept_devices, owner.device_id(), backup_id)
            });

        if names_the_active_device {
            prop_assert_eq!(response.status, StatusCode::CONFLICT);
            prop_assert_eq!(kept_devices, vec![owner_id, backup_id]);
        } else {
            prop_assert_eq!(response.status, StatusCode::OK);
            prop_assert_eq!(kept_devices, vec![owner_id]);
        }
    }

    #[test]
    fn test_request_backup_property_joining_fulfils_the_request(
        request_count in 0_usize..3,
    ) {
        let test = TestServer::start();
        let backup = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let second_id = second.device_id();
        let joined = block_on(async {
            let account = create_client_with_second(&test, &second).await;
            for _ in 0..request_count {
                request_backup(&test, &account.owner, &second_id).await;
            }
            let fill = BACKUP_ENDPOINT_FILL;
            let member = member_for(&second, &backup, fill, test.now());
            join_group(&test, &second, member).await
        });

        prop_assert_eq!(joined.status, StatusCode::OK);
        let after = read_state(&test);
        prop_assert!(after.requested_backups.is_empty());
        let member = after.server_group.find_member_of_device(&second_id);
        prop_assert!(member.is_some());
    }
}
