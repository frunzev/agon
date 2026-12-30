use agon_modules::devices::DeviceRole;
use agon_modules::tasks::{
    RUNNER_ACCEPTING, RUNNERS, Runner, SetAcceptingRunsRequest,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::device_place_fixtures::save_project;
use crate::support::server_properties::device_role_fixtures::DEVICE_PLACE;
use crate::support::server_properties::fixtures::{
    heartbeat_with, identity_from_seed, pair_device, sample_project,
    send_heartbeat,
};
use crate::support::server_properties::placed_account::{
    FOUNDER, PlacedAccount, any_memberships, leave_unmarked_places,
    open_placed_account,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const FOREIGN_ADDRESS_CASES: u32 = 8;
const FIRST_PLACE: usize = 0;
const RUNNER_SEED: u8 = 89;
const RUNNER_NAME: &str = "build-box";
const UNUSED_ADDRESS: &str = "github.com/acme/unused";

fn address_in(place: usize) -> String {
    format!("github.com/acme/place-{place}")
}

fn list_own_addresses(places: &[bool]) -> Vec<String> {
    let mut addresses = Vec::new();
    for (place, is_member) in places.iter().enumerate() {
        if *is_member {
            addresses.push(address_in(place));
        }
    }
    addresses
}

async fn save_addressed_projects(test: &TestServer, placed: &PlacedAccount) {
    for (place, workspace_id) in placed.workspace_ids.iter().enumerate() {
        let mut project = sample_project(*workspace_id);
        project.repositories[0].address = address_in(place);
        let saved = save_project(test, &placed.devices[FOUNDER], &project);
        assert_eq!(saved.await, StatusCode::OK);
    }
}

pub async fn announce_runner(
    test: &TestServer,
    placed: &PlacedAccount,
) -> DeviceId {
    let runner = identity_from_seed(RUNNER_SEED);
    let founder = &placed.devices[FOUNDER];
    pair_device(test, founder, &runner, RUNNER_NAME, DeviceRole::Runner).await;
    let mut heartbeat = heartbeat_with(&[], 1, 0);
    heartbeat.cached_repositories =
        (0..placed.workspace_ids.len()).map(address_in).collect();
    heartbeat
        .cached_repositories
        .push(UNUSED_ADDRESS.to_owned());
    send_heartbeat(test, &runner, &heartbeat).await;
    runner.device_id()
}

pub async fn switch_runner(
    test: &TestServer,
    caller: &DeviceIdentity,
    runner_id: &DeviceId,
    accepting_new_runs: bool,
) -> TestResponse {
    let path = RUNNER_ACCEPTING.replace(DEVICE_PLACE, &runner_id.0);
    let request = SetAcceptingRunsRequest { accepting_new_runs };
    test.put(caller, &path, &request).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FOREIGN_ADDRESS_CASES))]

    #[test]
    fn test_show_runner_to_property_only_own_addresses_are_named(
        memberships in any_memberships(),
        accepting_new_runs in any::<bool>(),
    ) {
        let answers = block_on(async {
            let test = TestServer::start();
            let placed = open_placed_account(&test, &memberships).await;
            save_addressed_projects(&test, &placed).await;
            let runner_id = announce_runner(&test, &placed).await;
            let test = leave_unmarked_places(&test, &placed, &memberships);
            let mut answers = Vec::new();
            for device in &placed.devices {
                let caller = &device.owner;
                let listed: Vec<Runner> =
                    test.get(caller, RUNNERS).await.json();
                let switched = switch_runner(
                    &test,
                    caller,
                    &runner_id,
                    accepting_new_runs,
                )
                .await;
                answers.push((listed, switched));
            }
            answers
        });

        for (places, (listed, switched)) in memberships.iter().zip(answers) {
            let own_addresses = list_own_addresses(places);
            prop_assert_eq!(&listed[0].cached_repositories, &own_addresses);
            if places[FIRST_PLACE] {
                let runner: Runner = switched.json();
                prop_assert_eq!(runner.cached_repositories, own_addresses);
            } else {
                prop_assert_eq!(switched.status, StatusCode::FORBIDDEN);
            }
        }
    }
}
