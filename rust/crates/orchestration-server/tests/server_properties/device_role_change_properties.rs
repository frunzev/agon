use axum::http::StatusCode;
use orchestration_core::device::{Device, DeviceKind, DeviceRole};
use orchestration_core::identifiers::DeviceId;
use proptest::prelude::*;

use crate::branching_fixtures::{
    claim_and_finish, claim_step, start_branching_run,
};
use crate::device_role_fixtures::{
    backup_path, change_role, create_account_with_second, device_kind,
    device_role, pair_device_of_kind, read_state,
};
use crate::fixtures::{
    create_account, heartbeat_with, identity_from_seed, send_heartbeat,
};
use crate::follow_up_fixtures::{end_run, run_ending_strategy};
use crate::lost_step_properties::{FIRST_STEP, FORK_SLOTS, fork_workflow};
use crate::requeue_fixtures::revoke_runner;
use crate::run_fixtures::start_claimed_run;
use crate::server_group_fixtures::start_group;
use crate::test_client::{TestServer, block_on};

const SECOND_SEED: u8 = 73;

fn expect_changed(is_allowed: bool) -> StatusCode {
    if is_allowed {
        StatusCode::OK
    } else {
        StatusCode::CONFLICT
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn test_change_device_role_property_only_computers_can_run_agents(
        role in device_role(),
        next_role in device_role(),
        kind in device_kind(),
    ) {
        let test = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let second_id = second.device_id();
        let changed = block_on(async {
            let account = create_account(&test).await;
            pair_device_of_kind(&test, &account, &second, role, kind).await;
            if role != DeviceRole::Client {
                let heartbeat = heartbeat_with(&[], 1, 0);
                send_heartbeat(&test, &second, &heartbeat).await;
            }
            change_role(&test, &account.owner, &second_id, next_role).await
        });

        let is_allowed = role == next_role
            || next_role == DeviceRole::Client
            || kind == DeviceKind::Computer;
        prop_assert_eq!(changed.status, expect_changed(is_allowed));
        let after = read_state(&test);
        let kept_role = if is_allowed { next_role } else { role };
        prop_assert_eq!(after.devices[&second_id].role, kept_role);
        if is_allowed {
            let device: Device = changed.json();
            prop_assert_eq!(&device, &after.devices[&second_id]);
        }
        let runs_agents =
            role != DeviceRole::Client && kept_role != DeviceRole::Client;
        prop_assert_eq!(after.runners.contains_key(&second_id), runs_agents);
    }

    #[test]
    fn test_change_device_role_property_a_busy_runner_stays_a_runner(
        ending in run_ending_strategy(),
    ) {
        let test = TestServer::start();
        let (while_busy, free_runner, afterwards) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let owner = &claimed.account.owner;
            let holder_id = claimed.holder.device_id();
            let other_id = claimed.other.device_id();
            let role = DeviceRole::Client;
            let while_busy = change_role(&test, owner, &holder_id, role).await;
            let free_runner = change_role(&test, owner, &other_id, role).await;
            end_run(&test, &claimed, ending).await;
            let afterwards = change_role(&test, owner, &holder_id, role).await;
            (while_busy, free_runner, afterwards)
        });

        prop_assert_eq!(while_busy.status, StatusCode::CONFLICT);
        prop_assert_eq!(free_runner.status, StatusCode::OK);
        prop_assert_eq!(afterwards.status, StatusCode::OK);
        prop_assert!(read_state(&test).runners.is_empty());
    }

    #[test]
    fn test_change_device_role_property_a_finished_step_frees_its_runner(
        holds_next_step in any::<bool>(),
    ) {
        let test = TestServer::start();
        let changed = block_on(async {
            let started =
                start_branching_run(&test, fork_workflow(), 1, FORK_SLOTS)
                    .await;
            let runner = &started.runners[0];
            claim_and_finish(&test, runner, FIRST_STEP, None).await;
            if holds_next_step {
                claim_step(&test, runner).await;
            }
            let owner = &started.account.owner;
            let role = DeviceRole::Client;
            change_role(&test, owner, &runner.device_id(), role).await
        });

        prop_assert_eq!(changed.status, expect_changed(!holds_next_step));
    }

    #[test]
    fn test_change_device_role_property_one_client_always_stays(
        other_role in device_role(),
        is_other_revoked in any::<bool>(),
    ) {
        let test = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let changed = block_on(async {
            let account = create_account(&test).await;
            let kind = DeviceKind::Computer;
            pair_device_of_kind(&test, &account, &second, other_role, kind)
                .await;
            if is_other_revoked {
                revoke_runner(&test, &account, &second).await;
            }
            let owner = &account.owner;
            let role = DeviceRole::Runner;
            change_role(&test, owner, &owner.device_id(), role).await
        });

        let has_other_client =
            other_role != DeviceRole::Runner && !is_other_revoked;
        prop_assert_eq!(changed.status, expect_changed(has_other_client));
        let client_count = read_state(&test)
            .devices
            .values()
            .filter(|device| {
                !device.revoked && device.role != DeviceRole::Runner
            })
            .count();
        prop_assert!(client_count > 0);
    }

    #[test]
    fn test_change_device_role_property_a_server_keeper_stays_a_client(
        names_the_active_device in any::<bool>(),
    ) {
        let changed = block_on(async {
            let fixture = start_group().await;
            let owner = &fixture.account.owner;
            let keeper_id = if names_the_active_device {
                owner.device_id()
            } else {
                fixture.backup_device.device_id()
            };
            let role = DeviceRole::Runner;
            change_role(&fixture.active, owner, &keeper_id, role).await
        });

        prop_assert_eq!(changed.status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_change_device_role_property_an_asked_keeper_stays_a_client(
        role in prop_oneof![
            Just(DeviceRole::Client),
            Just(DeviceRole::ClientAndRunner),
        ],
        is_withdrawn in any::<bool>(),
    ) {
        let test = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let second_id = second.device_id();
        let changed = block_on(async {
            let kind = DeviceKind::Computer;
            let account =
                create_account_with_second(&test, &second, role, kind).await;
            let owner = &account.owner;
            let path = backup_path(&second_id);
            let put = axum::http::Method::PUT;
            test.send_signed(owner, put, &path, Vec::new()).await;
            if is_withdrawn {
                let delete = axum::http::Method::DELETE;
                test.send_signed(owner, delete, &path, Vec::new()).await;
            }
            change_role(&test, owner, &second_id, DeviceRole::Runner).await
        });

        prop_assert_eq!(changed.status, expect_changed(is_withdrawn));
    }

    #[test]
    fn test_change_device_role_property_unknown_devices_are_not_found(
        unknown_name in "[a-z0-9]{1,20}",
        role in device_role(),
    ) {
        let test = TestServer::start();
        let second = identity_from_seed(SECOND_SEED);
        let (unknown, revoked, by_runner) = block_on(async {
            let account = create_account(&test).await;
            let kind = DeviceKind::Computer;
            let runner_role = DeviceRole::Runner;
            pair_device_of_kind(&test, &account, &second, runner_role, kind)
                .await;
            let owner = &account.owner;
            let owner_id = owner.device_id();
            let by_runner = change_role(&test, &second, &owner_id, role).await;
            revoke_runner(&test, &account, &second).await;
            let unknown_id = DeviceId(unknown_name);
            let unknown = change_role(&test, owner, &unknown_id, role).await;
            let revoked =
                change_role(&test, owner, &second.device_id(), role).await;
            (unknown, revoked, by_runner)
        });

        prop_assert_eq!(unknown.status, StatusCode::NOT_FOUND);
        prop_assert_eq!(revoked.status, StatusCode::NOT_FOUND);
        prop_assert_eq!(by_runner.status, StatusCode::FORBIDDEN);
    }
}
