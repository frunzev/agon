use agon_modules::devices::DeviceRole;
use agon_modules::tasks::{RUNNER_ACCEPTING, SetAcceptingRunsRequest};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::device_place_fixtures::{
    DevicePlace, any_place, expect_for_guest, pair_device_in,
};
use crate::support::server_properties::device_role_fixtures::change_role;
use crate::support::server_properties::fixtures::{
    heartbeat_with, identity_from_seed, send_heartbeat,
};
use crate::support::server_properties::library_access_fixtures::OTHER_NAME;
use crate::support::server_properties::outsider_access_properties::{
    Neighbours, start_neighbours,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const GUEST_CHANGE_CASES: u32 = 8;
const DEVICE_SEED: u8 = 45;
const DEVICE_PLACE: &str = "{device_id}";

async fn start_with_device(
    test: &TestServer,
    place: DevicePlace,
) -> (Neighbours, DeviceIdentity) {
    let neighbours = start_neighbours(test, OTHER_NAME).await;
    let device = identity_from_seed(DEVICE_SEED);
    let role = DeviceRole::ClientAndRunner;
    pair_device_in(test, &neighbours, &device, role, place).await;
    send_heartbeat(test, &device, &heartbeat_with(&[], 1, 0)).await;
    (neighbours, device)
}

async fn pause_runner(
    test: &TestServer,
    caller: &DeviceIdentity,
    device: &DeviceIdentity,
) -> StatusCode {
    let path = RUNNER_ACCEPTING.replace(DEVICE_PLACE, &device.device_id().0);
    let pause = SetAcceptingRunsRequest {
        accepting_new_runs: false,
    };
    test.put(caller, &path, &pause).await.status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GUEST_CHANGE_CASES))]

    #[test]
    fn test_change_role_property_a_guest_changes_only_a_device_it_reaches(
        place in any_place(),
    ) {
        let test = TestServer::start();
        let role = DeviceRole::Client;
        let (by_guest, by_owner, before, after_guest) = block_on(async {
            let (neighbours, device) = start_with_device(&test, place).await;
            let device_id = device.device_id();
            let guest = &neighbours.outsider.owner;
            let owner = &neighbours.owner.owner;
            let before = read_state(&test);
            let by_guest = change_role(&test, guest, &device_id, role).await;
            let after_guest = read_state(&test);
            let by_owner = change_role(&test, owner, &device_id, role).await;
            (by_guest.status, by_owner.status, before, after_guest)
        });

        prop_assert_eq!(by_guest, expect_for_guest(place));
        if by_guest != StatusCode::OK {
            prop_assert_eq!(after_guest, before);
        }
        prop_assert_eq!(by_owner, StatusCode::OK);
    }

    #[test]
    fn test_switch_accepting_property_a_guest_pauses_only_a_runner_it_reaches(
        place in any_place(),
    ) {
        let test = TestServer::start();
        let (by_guest, allowed, before, after_guest) = block_on(async {
            let (neighbours, device) = start_with_device(&test, place).await;
            let guest = &neighbours.outsider.owner;
            let owner = &neighbours.owner.owner;
            let before = read_state(&test);
            let by_guest = pause_runner(&test, guest, &device).await;
            let after_guest = read_state(&test);
            let by_owner = pause_runner(&test, owner, &device).await;
            let by_itself = pause_runner(&test, &device, &device).await;
            (by_guest, [by_owner, by_itself], before, after_guest)
        });

        prop_assert_eq!(by_guest, expect_for_guest(place));
        if by_guest != StatusCode::OK {
            prop_assert_eq!(after_guest, before);
        }
        prop_assert_eq!(allowed, [StatusCode::OK; 2]);
    }
}
