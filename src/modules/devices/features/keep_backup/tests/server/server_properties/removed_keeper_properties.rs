use agon_modules::devices::{
    DeviceRole, PeerAddress, RevokeDeviceRequest, list_known_callers,
    revocation_statement,
};
use agon_shared::ids::DeviceId;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::{
    OWNER_SEED, create_project, identity_from_seed, pair_device,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_work;
use crate::support::server_properties::server_group_fixtures::{
    BACKUP_SEED, GroupFixture, copy_to_backup, replica_path, start_group,
    term_for,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const CASES: u32 = 8;
const CLIENT_SEED: u8 = 61;
const FAREWELL_SECONDS: i64 = 600;
const LONGEST_WAIT_SECONDS: i64 = 1200;
const FIRST_TAKEOVER_NUMBER: u64 = 2;
const LATEST_TAKEOVER_NUMBER: u64 = 1000;
pub const ACTIVE_HOST_STAYS: &str = "this device runs the app server; revoke it on a computer that keeps a \
     backup";

fn knows(test: &TestServer, address: Option<&PeerAddress>) -> bool {
    let known = list_known_callers(&read_state(test), test.now()).addresses;
    address.is_some_and(|address| known.contains(address))
}

fn address_of(test: &TestServer, device_id: &DeviceId) -> Option<PeerAddress> {
    let device = read_state(test).devices.remove(device_id)?;
    device.peer_address.map(|signed| signed.address)
}

async fn ask_to_revoke(
    test: &TestServer,
    revoker_seed: u8,
    target_id: &DeviceId,
) -> TestResponse {
    let revoker = identity_from_seed(revoker_seed);
    let request = RevokeDeviceRequest {
        approval_signature: revoker.sign(&revocation_statement(target_id)),
        kept_devices: None,
    };
    let path = format!("/devices/{}/revoke", target_id.0);
    test.post(&revoker, &path, &request).await
}

fn replace_active_server(fixture: &GroupFixture, number: u64) {
    block_on(copy_to_backup(fixture)).expect("the backup copies");
    fixture.active.server.step_down().expect("it steps down");
    let term = term_for(&fixture.backup_device, &fixture.backup, number);
    fixture
        .backup
        .server
        .take_over(&term)
        .expect("it takes over");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_list_known_callers_property_a_removed_keeper_hears_it_briefly(
        elapsed_seconds in 0..LONGEST_WAIT_SECONDS,
    ) {
        let GroupFixture { active, account, backup_device, .. } =
            block_on(start_group());
        let backup_id = backup_device.device_id();
        let address = address_of(&active, &backup_id);
        block_on(revoke(&active, &account, BACKUP_SEED));
        active.clock.advance(TimeDelta::seconds(elapsed_seconds));

        let is_known = knows(&active, address.as_ref());

        prop_assert_eq!(is_known, elapsed_seconds < FAREWELL_SECONDS);
    }

    #[test]
    fn test_list_known_callers_property_other_removed_devices_hear_nothing(
        elapsed_seconds in 0..LONGEST_WAIT_SECONDS,
        role in prop_oneof![
            Just(DeviceRole::Client),
            Just(DeviceRole::Runner),
            Just(DeviceRole::ClientAndRunner),
        ],
    ) {
        let GroupFixture { active, account, .. } = block_on(start_group());
        let other = identity_from_seed(CLIENT_SEED);
        block_on(pair_device(&active, &account, &other, "other", role));
        let address = address_of(&active, &other.device_id());
        prop_assert!(knows(&active, address.as_ref()));
        block_on(revoke(&active, &account, CLIENT_SEED));
        active.clock.advance(TimeDelta::seconds(elapsed_seconds));

        prop_assert!(!knows(&active, address.as_ref()));
    }

    #[test]
    fn test_fetch_replica_property_a_removed_keeper_gets_no_data(
        after in 0..u64::MAX,
    ) {
        let GroupFixture { active, account, backup_device, .. } =
            block_on(start_group());
        block_on(revoke(&active, &account, BACKUP_SEED));

        let path = replica_path(after);
        let answer = block_on(active.get(&backup_device, &path));

        prop_assert_eq!(answer.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(answer.error_message(), "the device has been revoked");
    }

    #[test]
    fn test_revoke_device_property_the_running_app_server_moves_first(
        revoker_seed in prop_oneof![Just(BACKUP_SEED), Just(CLIENT_SEED)],
    ) {
        let GroupFixture { active, account, .. } = block_on(start_group());
        let client = identity_from_seed(CLIENT_SEED);
        let role = DeviceRole::Client;
        block_on(pair_device(&active, &account, &client, "client", role));
        let owner_id = account.owner.device_id();
        let before = read_state(&active);

        let answer = block_on(ask_to_revoke(&active, revoker_seed, &owner_id));

        prop_assert_eq!(answer.status, StatusCode::CONFLICT);
        prop_assert_eq!(answer.error_message(), ACTIVE_HOST_STAYS);
        prop_assert_eq!(read_state(&active), before);
    }

    #[test]
    fn test_revoke_device_property_a_replaced_app_server_can_be_removed(
        number in FIRST_TAKEOVER_NUMBER..LATEST_TAKEOVER_NUMBER,
    ) {
        let fixture = block_on(start_group());
        replace_active_server(&fixture, number);
        let owner_id = identity_from_seed(OWNER_SEED).device_id();

        let answer =
            block_on(ask_to_revoke(&fixture.backup, BACKUP_SEED, &owner_id));

        prop_assert_eq!(answer.status, StatusCode::OK);
        let after = read_state(&fixture.backup);
        prop_assert!(after.devices[&owner_id].revoked);
        let kept = after.server_group.find_member_of_device(&owner_id);
        prop_assert!(kept.is_none());
    }

    #[test]
    fn test_revoke_device_property_a_replaced_app_server_leaves_its_data(
        number in FIRST_TAKEOVER_NUMBER..LATEST_TAKEOVER_NUMBER,
    ) {
        let fixture = block_on(start_group());
        block_on(create_project(&fixture.active, &fixture.account));
        replace_active_server(&fixture, number);
        let before = read_work(&fixture.backup);
        let owner_id = fixture.account.owner.device_id();

        let answer =
            block_on(ask_to_revoke(&fixture.backup, BACKUP_SEED, &owner_id));

        prop_assert_eq!(answer.status, StatusCode::OK);
        prop_assert_eq!(before.projects.len(), 1);
        prop_assert_eq!(read_work(&fixture.backup), before);
    }
}
